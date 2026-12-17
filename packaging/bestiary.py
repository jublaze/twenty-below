"""Combine two Meshy clips on one skin. Build animated wing and leg weights for the three nonstandard creatures."""
import json
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INBOX = ROOT / ".local" / "mesh12"
ART = ROOT / ".private"


def read(name):
    with (INBOX / (name + ".glb")).open("rb") as f:
        magic, version, size, n, kind = struct.unpack("<4s4I", f.read(20))
        assert magic == b"glTF" and version == 2 and kind == 0x4E4F534A
        data = json.loads(f.read(n))
        m, tag = struct.unpack("<II", f.read(8))
        buf = bytearray(f.read(m))
        assert len(buf) == m and tag == 0x004E4942 and len(data["buffers"]) == 1
        return data, buf


def pack(data, buf, name):
    data["buffers"][0]["byteLength"] = len(buf)
    meta = json.dumps(data, separators=(",", ":")).encode()
    meta += b" " * (-len(meta) % 4)
    buf.extend(bytes(-len(buf) % 4))
    with (ART / f"beast{name}.glb").open("wb") as f:
        f.write(struct.pack("<4s4I", b"glTF", 2, 28 + len(meta) + len(buf), len(meta), 0x4E4F534A))
        f.write(meta)
        f.write(struct.pack("<II", len(buf), 0x004E4942))
        f.write(buf)


def view(data, buf, payload):
    buf.extend(bytes(-len(buf) % 4))
    data["bufferViews"].append(dict(buffer=0, byteOffset=len(buf), byteLength=len(payload)))
    buf.extend(payload)
    return len(data["bufferViews"]) - 1


def combine(i):
    data, buf = read(i + "e")
    src, motion = read(i + "f")
    names = [n.get("name") for n in data["nodes"]]
    data["animations"][0]["name"] = "Idle"
    attack = src["animations"][0]
    attack["name"] = "Attack"
    for channel in attack["channels"]:
        target = channel["target"]
        name = src["nodes"][target["node"]]["name"]
        assert names.count(name) == 1
        target["node"] = names.index(name)
    remap = {}
    for sampler in attack["samplers"]:
        for key in ["input", "output"]:
            k = sampler[key]
            if k not in remap:
                acc = src["accessors"][k].copy()
                old = src["bufferViews"][acc["bufferView"]]
                p = old.get("byteOffset", 0)
                ref = view(data, buf, motion[p:p + old["byteLength"]])
                if "byteStride" in old:
                    data["bufferViews"][ref]["byteStride"] = old["byteStride"]
                acc["bufferView"] = ref
                remap[k] = len(data["accessors"])
                data["accessors"].append(acc)
            sampler[key] = remap[k]
    data["animations"].append(attack)
    return data, buf


def articulated(i):
    data, buf = read(i + "b")
    spider = i == "18"
    rat = i == "15"
    assert len(data["nodes"]) == 1
    attrs = data["meshes"][0]["primitives"][0]["attributes"]
    pos = data["accessors"][attrs["POSITION"]]
    block = data["bufferViews"][pos["bufferView"]]
    start = block.get("byteOffset", 0) + pos.get("byteOffset", 0)
    xyz = [struct.unpack_from("<fff", buf, start + j * block.get("byteStride", 12)) for j in range(pos["count"])]

    def acc(fmt, shape, rows, **kwargs):
        binary = b"".join(struct.pack("<" + fmt, *row) for row in rows)
        data["accessors"].append(dict(bufferView=view(data, buf, binary), componentType=5121 if "B" in fmt else 5126,
                                      type=shape, count=len(rows), **kwargs))
        return len(data["accessors"]) - 1

    # Pivot the forelegs or folded sails around their roots, with a soft blend
    # through the shoulders. Keep grounded feet planted while the chest rises.
    pivots = [(0, 0, 0), (0, -.1, .12), (0, -.17, -.24)]
    for sign in [-1, 1]:
        pivots.append((sign * .21, .02, .25) if spider else (sign * .14, .12, -.05))
    joints, weights = [], []

    def ramp(v, a, b):
        t = min(1, max(0, (v - a) / (b - a)))
        return t * t * (3 - 2 * t)

    for x, y, z in xyz:
        side = ramp(abs(x), .18, .43)
        if rat:
            side *= ramp(z, .04, .45) * ramp(y, -.08, .25)
        elif spider:
            side *= ramp(z, .05, .48)
        else:
            side *= ramp(y, .0, .5)
        lift = ramp(y, pos["min"][1] + .01, -.05) * (1 - side)
        rear = lift * ramp(-z, .05, .45)
        joints.append((0, 1, 2, 3 if x < 0 else 4))
        weights.append((1 - lift - side, lift - rear, rear, side))
    attrs["JOINTS_0"] = acc("4B", "VEC4", joints)
    attrs["WEIGHTS_0"] = acc("4f", "VEC4", weights)
    inv = [(1,0,0,0,0,1,0,0,0,0,1,0,-x,-y,-z,1) for x,y,z in pivots]
    data["nodes"][0].pop("matrix", None)
    data["nodes"][0]["skin"] = 0
    for name, point in zip(["Root", "Head", "Tail", "Left", "Right"], pivots):
        data["nodes"].append(dict(name=name, translation=point))
    data["nodes"][1]["children"] = [2,3,4,5]
    data["scenes"][0]["nodes"].append(1)
    data["skins"] = [dict(inverseBindMatrices=acc("16f", "MAT4", inv), joints=[1,2,3,4,5], skeleton=1)]
    data["animations"] = []
    for name, duration in [("Idle", 2.8), ("Attack", .52)]:
        clip = dict(name=name, samplers=[], channels=[])
        times = acc("f", "SCALAR", [(duration*t/24,) for t in range(25)], min=[0], max=[duration])
        for bone in range(1, 5):
            rotations = []
            for t in range(25):
                phase = t / 24
                wave = math.sin(phase * math.tau) if name == "Idle" else math.sin(phase * math.tau) * math.sin(math.pi * phase)
                a = wave * ([0,.024,.039,-.049,.049] if name == "Idle" else [0,-.27,.22,-.34,.34])[bone]
                axis = (1,0,0) if bone == 1 else (0,1,0) if bone == 2 else (0,0,1)
                rotations.append((*[v * math.sin(a/2) for v in axis], math.cos(a/2)))
            clip["samplers"].append(dict(input=times, output=acc("4f","VEC4",rotations)))
            clip["channels"].append(dict(sampler=bone-1, target=dict(node=bone+1,path="rotation")))
        data["animations"].append(clip)
    return data, buf


if __name__ == "__main__":
    for number in sys.argv[1:]:
        model, binary = articulated(number) if number in ["14","15","18"] else combine(number)
        part = model["meshes"][0]["primitives"][0]
        pos = model["accessors"][part["attributes"]["POSITION"]]
        print(number, [round(b-a,3) for a,b in zip(pos["min"],pos["max"])], len(model["skins"][0]["joints"]), len(binary))
        pack(model, binary, number)
