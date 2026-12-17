extends Node3D

const TILE = 5.0
var STONE = [0x38404f, 0x41485a, 0x39465a, 0x475160, 0x3b4853, 0x424758]
const GOLD = 0xc9954e
const FIRE = 0xffb552
const ICE = 0x61ecff
var gate: Node3D
var bell: Node3D
var purse: Node3D
var lights: Array[OmniLight3D] = []
var rng := RandomNumberGenerator.new()
var paints := {}
var groups := {}
var row_data: PackedStringArray

func paint(rgb: int, glow := false) -> StandardMaterial3D:
	var key := rgb + (0x1000000 if glow else 0)
	if not paints.has(key):
		var mat := StandardMaterial3D.new()
		mat.albedo_color = Color.hex((rgb << 8) | 255)
		mat.roughness = 0.84
		if glow:
			mat.emission_enabled = true
			mat.emission = mat.albedo_color
			mat.emission_energy_multiplier = 2.2
		paints[key] = mat
	return paints[key]

func part(parent: Node3D, shape: PrimitiveMesh, pos: Vector3, rgb: int, glow := false) -> MeshInstance3D:
	var obj := MeshInstance3D.new()
	obj.mesh = shape
	obj.material_override = paint(rgb, glow)
	parent.add_child(obj)
	obj.position = pos
	return obj

func box(parent: Node3D, pos: Vector3, size: Vector3, rgb: int, glow := false) -> MeshInstance3D:
	var mesh := BoxMesh.new()
	mesh.size = size
	return part(parent, mesh, pos, rgb, glow)

func cylinder(parent: Node3D, pos: Vector3, bottom: float, top: float, height: float, rgb: int, glow := false) -> MeshInstance3D:
	var mesh := CylinderMesh.new()
	mesh.radial_segments = 16
	mesh.rings = 1
	mesh.top_radius = top
	mesh.bottom_radius = bottom
	mesh.height = height
	return part(parent, mesh, pos, rgb, glow)

func solid(pos: Vector3, size: Vector3, rgb: int, yaw := 0.0, roll := 0.0):
	var basis := Basis(Vector3.UP, yaw) * Basis(Vector3.BACK, roll)
	if not groups.has(rgb):
		groups[rgb] = []
	groups[rgb].append(Transform3D(basis.scaled_local(size), pos))

func batch():
	for key in groups:
		var inst := MultiMeshInstance3D.new()
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		var cube := BoxMesh.new()
		cube.material = paint(key)
		mm.mesh = cube
		mm.instance_count = groups[key].size()
		for i in mm.instance_count:
			mm.set_instance_transform(i, groups[key][i])
		inst.multimesh = mm
		add_child(inst)
	groups.clear()

func glow_at(p: Vector3, rgb: int, power: float, radius: float):
	var light := OmniLight3D.new()
	add_child(light)
	light.position = p
	light.light_color = paint(rgb).albedo_color
	light.omni_range = radius
	light.light_energy = power
	light.omni_attenuation = 1.5
	light.set_meta("power", power)
	lights.append(light)

func _process(_dt: float):
	var t := Time.get_ticks_msec() * 0.001
	for l in lights:
		l.light_energy = float(l.get_meta("power")) * (1.0 + 0.035 * sin(6.0*t+l.position.x) + 0.025 * sin(13*t))

func anchor(p: Vector3) -> Node3D:
	var root := Node3D.new()
	add_child(root)
	root.position = p
	return root

func chain(p: Vector3):
	for j in 19:
		var link := TorusMesh.new()
		link.inner_radius = 0.088
		link.outer_radius = 0.132
		link.rings = 12
		link.ring_segments = 6
		var obj := part(self,link,p+Vector3.UP*(0.18+j*0.22),0x947555)
		obj.rotation = Vector3(PI/2,j%2*PI/2,0)
		obj.scale.z = 1.5

func lamp(p: Vector3):
	cylinder(self,p+Vector3.UP*0.42,0.17,0.11,0.84,0x342b2b)
	cylinder(self,p+Vector3.UP*0.94,0.12,0.3,0.22,GOLD)
	cylinder(self,p+Vector3.UP*1.17,0.18,0.04,0.36,FIRE,true)
	cylinder(self,p+Vector3(0.075,1.34,0),0.077,0.01,0.29,0xffda8b,true)
	glow_at(p+Vector3.UP*1.62,FIRE,5.0,5.0)

func wall(p: Vector3, yaw: float):
	var axis := Basis(Vector3.UP,yaw)
	solid(p+axis*Vector3(0,2,-0.17),Vector3(5.15,4.5,0.22),0x151b25,yaw)
	for level in 8:
		var x := -2.5
		while x<2.48:
			var w := minf(2.5-x, rng.randf_range(0.78,1.51))
			if 2.5-x-w < 0.32:
				w = 2.5-x
			solid(p+axis*Vector3(x+w/2,0.265+level*0.53,0),Vector3(w-0.023,0.503,rng.randf_range(0.18,0.29)),STONE[rng.randi()%6],yaw)
			x+=w
	for y in [0.14,3.32,3.56]:
		solid(p+Vector3.UP*y,Vector3(5.03,0.21,0.42),0x252e3d,yaw)

func arch(p: Vector3, yaw: float):
	var axis := Basis(Vector3.UP,yaw)
	for side in [-1,1]:
		var foot := p+axis*Vector3(2.32*side,0,0)
		solid(foot+Vector3.UP*1.3,Vector3(0.51,2.65,0.6),0x273442,yaw)
		for y in [0.15,0.39,2.42,2.65]:
			solid(foot+Vector3.UP*y,Vector3(0.7,0.2,0.72),0x55616a,yaw)
		solid(foot+Vector3.UP*2.53,Vector3(0.66,0.055,0.68),GOLD,yaw)
	for j in range(-6,7):
		var angle := j*PI/13.0
		solid(p+axis*Vector3(2.25*sin(angle),2.45+1.44*cos(angle),0),Vector3(0.54-absf(angle)*0.1,0.47,0.56),0x9b774c if j==0 else STONE[(j+6)%6],yaw,-angle)


var hearth: Node3D
var warden: Node3D

func sign_at(p: Vector3, word: String, color: Color):
	var signpost := Label3D.new()
	signpost.text = word
	signpost.position = p+Vector3.UP*2.08
	signpost.font_size = 60
	signpost.pixel_size = 0.004
	signpost.outline_size = 17
	signpost.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	signpost.modulate = color
	add_child(signpost)

func make(rows: Array, depth: int):
	rng.seed = 412+depth
	var zone := int(ceil(depth/4.0))
	var palette := [0x805540,0x39465a,0x24515a,0x574870,0x61423e,0x566880]
	for i in 6:
		var tint := Color.hex((palette[zone]<<8)|255).lightened(i*0.033)
		STONE[i] = tint.to_rgba32()>>8
	row_data = PackedStringArray(rows)
	for y in row_data.size():
		for x in row_data[y].length():
			var mark := row_data[y][x]
			if mark=="#":
				continue
			var p := Vector3(x*TILE,0,y*TILE)
			if depth>0:
				solid(p+Vector3.UP*4.35,Vector3(5.1,0.4,5.1),0x1d2330)
			solid(p-Vector3.UP*0.15,Vector3(5,0.22,5),0x172126)
			for i in 4:
				for j in 4:
					solid(p+Vector3(i*1.25-1.875,-0.061,j*1.25-1.875),Vector3(1.23,0.12,1.23),STONE[rng.randi()%6])
			for i in 4:
				var d: Vector2i = [Vector2i.UP,Vector2i.RIGHT,Vector2i.DOWN,Vector2i.LEFT][i]
				var edge := p+Vector3(d.x,0,d.y)*2.5
				if row_data[y+d.y][x+d.x]=="#":
					wall(edge,-PI/2*i)
					if depth==0:
						var axis := Basis(Vector3.UP,-PI/2*i)
						for side in [-1.0,1.0]:
							var pane: Vector3 = edge+axis*Vector3(side*1.28,1.82,0.2)
							box(self,pane,Vector3(0.74,1.2,0.05),0xffb756,true).rotation.y=-PI/2*i
							solid(pane+axis*Vector3(0,0,0.06),Vector3(0.08,1.3,0.08),0x3b201b,-PI/2*i)
							solid(pane+axis*Vector3(0,0,0.08),Vector3(0.85,0.085,0.08),0x3b201b,-PI/2*i)
						for j in 6:
							solid(edge+axis*Vector3(0,3.85+j*0.32,0.48-j*0.29),Vector3(5,0.38,0.52),0x433344,-PI/2*i)
					elif zone>1:
						var axis := Basis(Vector3.UP,-PI/2*i)
						for j in 6:
							var h := rng.randf_range(0.36,1.6)
							var point: Vector3 = edge+axis*Vector3(j*0.8-2,3.65-h/2,0.28)
							if zone==4:
								solid(point,Vector3(0.17,3.2,0.17),0xaa6941)
							elif zone==3:
								solid(point,Vector3(0.42,h,0.16),0x967ab2,0.8,0.3)
							else:
								cylinder(self,point,0.012,0.16,h,0x88c9d7)
				elif i<2:
					arch(edge,-PI/2*i)
			if depth==0 or mark in ["J","S","K","B","L","F","V"]:
				lamp(p+Vector3(-1.87,0,-1.82))
			if depth==0:
				var word: String = {"I":"THE LANTERN INN","H":"SHRINE","A":"BANK","S":"THE WELL","P":"SHOP"}.get(mark,"")
				if word:
					sign_at(p+Vector3(0.67,0.28,0.7),word,Color("ffe2a6"))
					cylinder(self,p+Vector3(1.35,0.5,1.4),0.52,0.47,1,0x655242)
					cylinder(self,p+Vector3(1.35,1.08,1.4),0.61,0.58,0.16,GOLD)
				continue
			if mark=="F":
				var saint := model("saint"+str((depth-1)%14),p+Vector3(1.68,0.62,0))
				saint.rotation.y = -PI/2
				var bounds := AABB()
				for node in saint.find_children("*","MeshInstance3D",true,false):
					var bb: AABB = saint.global_transform.affine_inverse()*node.global_transform*node.get_aabb()
					bounds = bounds.merge(bb) if bounds.has_volume() else bb
				saint.scale = Vector3.ONE*1.65/maxf(0.1,bounds.size.y)
				cylinder(self,p+Vector3(1.68,0.31,0),0.75,0.7,0.62,0x56697a)
				glow_at(p+Vector3.UP*1.9,ICE,1.4,4)
			if mark=="U":
				var pos := p+Vector3(-1.65,0,1.52)
				cylinder(self,pos+Vector3.UP*0.5,0.35,0.21,1,0x604536)
				cylinder(self,pos+Vector3.UP,0.23,0.56,0.32,GOLD)
				hearth=anchor(pos)
				for i in 6:
					cylinder(hearth,Vector3(sin(i)*0.24,1.42,cos(i)*0.24),0.17,0,0.57+0.1*i,FIRE,true)
				var fire := OmniLight3D.new()
				fire.light_color=Color("ff974e")
				fire.light_energy=5
				fire.position.y=1.8
				hearth.add_child(fire)
			if mark in ["D","R","C"]:
				var altar := p+Vector3(-1.55,0,1.55)
				cylinder(self,altar+Vector3.UP*0.7,0.35,0.29,1.4,0x594457)
				var gem := box(self,altar+Vector3.UP*1.8,Vector3(0.35,0.35,0.35),{"D":GOLD,"R":ICE,"C":0xe5414f}[mark],true)
				gem.rotation=Vector3(0.6,0.2,0.7)
			if mark=="K":
				warden=anchor(p)
				var seal := TorusMesh.new()
				seal.inner_radius=0.42
				seal.outer_radius=0.47
				part(warden,seal,Vector3.UP*1.42,0xe35043,true).rotation.x=PI/2
				box(warden,Vector3.UP*1.42,Vector3(0.21,0.9,0.21),0xf44b3b,true)
				lamp(p+Vector3(-1.85,0,1.83))
				glow_at(p+Vector3(1.8,2,0),0x96cfff,3.2,4.3)
			if mark in ["S","L"]:
				chain(p+Vector3(-1.32,0,0))
			if mark=="S":
				for j in 5:
					solid(p+Vector3(-0.62-j*0.37,0.11*j,0),Vector3(0.4,0.25,2.55),0x667584)
			if mark=="J":
				cylinder(self,p+Vector3(0,2.8,1.86),0.05,0.05,2.75,GOLD)
				cylinder(self,p+Vector3(0,1.35,1.86),0.15,0.075,0.28,FIRE,true)
				glow_at(p+Vector3(0,2.4,1.42),0xffca89,1.3,4)
			if mark=="G":
				gate = anchor(p+Vector3(0,0,-2.5))
				for j in range(-5,6):
					box(gate,Vector3(j*0.37,2,0),Vector3(0.1,4,0.1),0x776754)
				for j in [0.7,1.85,2.9]:
					box(gate,Vector3(0,j,0),Vector3(4.6,0.11,0.14),0x493b35)
			if mark=="T":
				for j in 3:
					var hoop := TorusMesh.new()
					hoop.outer_radius = 1.36-j*0.34
					hoop.inner_radius = hoop.outer_radius-0.033
					part(self,hoop,p+Vector3.UP*0.04,ICE,true)
				for j in 17:
					box(self,p+Vector3(rng.randf_range(-1,1),rng.randf_range(0.2,2.5),rng.randf_range(-1,1)),Vector3(0.035,0.11,0.035),ICE,true)
				glow_at(p+Vector3.UP,ICE,6,6)
			if mark in ["B","V"]:
				var offset := Vector3(1.32,0,0) if mark=="B" else Vector3(0,0,1.5)
				var obj := anchor(p+offset)
				cylinder(self,p+offset+Vector3.UP*0.60,0.44,0.31,1.20,0x778493)
				cylinder(obj,Vector3.UP*1.39,0.255,0.13,0.36,0x9eaeb9 if mark=="B" else GOLD)
				if mark=="B":
					cylinder(obj,Vector3.UP*1.25,0.30,0.26,0.09,0xc8d9e4)
					cylinder(obj,Vector3.UP*1.54,0.15,0.09,0.13,0xc8d9e4)
					var handle := TorusMesh.new()
					handle.outer_radius = 0.091
					handle.inner_radius = 0.054
					part(obj,handle,Vector3.UP*1.68,GOLD).rotation.z=PI/2
				cylinder(obj,Vector3.UP*1.58,0.05,0.06,0.1,GOLD)
				glow_at(p+offset+Vector3.UP*2.1,0xffdd8f,0.55,4)
				if mark=="B":
					bell=obj
				else:
					purse=obj
	batch()

func model(key: String, p: Vector3) -> Node3D:
	var root := anchor(p)
	var path := ProjectSettings.globalize_path("res://../.private/"+key+".glb")
	if FileAccess.file_exists(path) and not OS.get_cmdline_user_args().has("--standins"):
		var doc := GLTFDocument.new()
		var data := GLTFState.new()
		if doc.append_from_file(path,data)==OK:
			var actor := doc.generate_scene(data)
			if actor:
				root.add_child(actor)
				var players := actor.find_children("*","AnimationPlayer",true,false)
				if not players.is_empty():
					root.set_meta("player",players[0])
					# Clips are optional. The camera works with static models too.
				return root
	# Public stand-ins are simple board pieces with a contrasting face marker.
	var tint: int = {"fighter":0x308780,"wizard":0x7454bd,"enemy":0xa24c34,"alyssa":0x6f9968,"orinda":0xd49e61,"regis":0x3261aa}.get(key,0x80a1b8)
	cylinder(root,Vector3.UP*0.48,0.41,0.22,0.96,tint)
	cylinder(root,Vector3.UP*1.12,0.29,0.24,0.41,GOLD)
	box(root,Vector3(0,1.14,0.24),Vector3(0.38,0.095,0.04),ICE,true)
	if key=="wizard":
		cylinder(root,Vector3.UP*1.54,0.45,0,0.62,tint)
	if key=="enemy":
		for side in [-1,1]:
			cylinder(root,Vector3(side*0.22,1.43,0),0.11,0,0.4,tint)
	return root

func creature(kind: int, level: int) -> Node3D:
	if kind==14:
		var drake := model("enemy",Vector3.ZERO)
		drake.scale=Vector3.ONE*(1.65 if drake.has_meta("player") else 0.94)
		return drake
	var root := anchor(Vector3.ZERO)
	var skin: int = [0xab6536,0x64804a,0x588773,0xab7452,0xbd7887,0x677a52,0x906142,0x54407e,0x779da1,0x6f4641,0xa07761,0x6d8aaa,0xb2adb8,0x9f3829][kind]
	var trim := 0xe9b951 if level>=12 else 0x9c8273
	var shape := 0.80 if kind in [0,1,3] else (1.08 if kind in [5,10,11] else 0.95)
	root.scale=Vector3.ONE*shape
	cylinder(root,Vector3.UP*0.79,0.36,0.42,0.62,0x352a37)
	cylinder(root,Vector3.UP*0.65,0.4,0.394,0.09,trim)
	cylinder(root,Vector3.UP*1.35,0.36,0.32,0.54,skin)
	cylinder(root,Vector3.UP*1.64,0.36,0.22,0.17,0x302838)
	if kind in [0,5,6,9]:
		box(root,Vector3(0,1.26,0.35),Vector3(0.45,0.22,0.34),skin)
	for side in [-1.0,1.0]:
		var x: float=side*0.21
		cylinder(root,Vector3(x,0.28,0),0.15,0.14,0.51,0x33283a)
		box(root,Vector3(x,0.105,0.07),Vector3(0.27,0.2,0.42),0x211e29)
		cylinder(root,Vector3(x*2.18,0.86,0.115),0.105,0.14,0.52,skin).rotation.x=-0.48
		cylinder(root,Vector3(x*2.1,1.04,0),0.2,0.13,0.24,trim)
		box(root,Vector3(x*0.77,1.44,0.31),Vector3(0.155,0.064,0.058),0xffc141,true).rotation.z=side*0.26
		cylinder(root,Vector3(x*1.48,1.58,0),0.15,0,0.54,0xfce2ba if kind in [9,13] else skin).rotation.z=-side*(0.6 if kind in [0,9,13] else 1.14)
		if kind in [4,12,13]:
			box(root,Vector3(x*2.25,1.13,-0.25),Vector3(0.48,0.97,0.11),skin).rotation.z=-side*0.5
		if kind in [2,5,8,9,12]:
			cylinder(root,Vector3(x*0.68,1.23,0.39),0.057,0,0.22,0xf2dcac)
		if level>10:
			cylinder(root,Vector3(x,1.79,0.16),0.08,0,0.33,trim)
	if kind==0:
		cylinder(root,Vector3(0,0.53,-0.45),0.04,0.165,0.87,skin).rotation.x=1.1
	if kind==3:
		cylinder(root,Vector3(0,1.05,0.34),0.065,0.26,0.54,0x904222)
	return root
