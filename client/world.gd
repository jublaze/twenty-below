extends Node3D

const TILE = 5.0
const STONE = [0x38404f, 0x41485a, 0x39465a, 0x475160, 0x3b4853, 0x424758]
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


func make(path: String):
	rng.seed = 412
	row_data = FileAccess.get_file_as_string(path).strip_edges().replace("\r","").split("\n")
	for y in row_data.size():
		for x in row_data[y].length():
			var mark := row_data[y][x]
			if mark=="#":
				continue
			var p := Vector3(x*TILE,0,y*TILE)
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
				elif i<2:
					arch(edge,-PI/2*i)
			if mark in ["J","S","K","B","L","F","V"]:
				lamp(p+Vector3(-1.87,0,-1.82))
			if mark=="K":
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
	var tint: int = {"fighter":0x308780,"wizard":0x7454bd,"enemy":0xa24c34,"spring":0x80a1b8}[key]
	cylinder(root,Vector3.UP*0.48,0.41,0.22,0.96,tint)
	cylinder(root,Vector3.UP*1.12,0.29,0.24,0.41,GOLD)
	box(root,Vector3(0,1.14,0.24),Vector3(0.38,0.095,0.04),ICE,true)
	if key=="wizard":
		cylinder(root,Vector3.UP*1.54,0.45,0,0.62,tint)
	if key=="enemy":
		for side in [-1,1]:
			cylinder(root,Vector3(side*0.22,1.43,0),0.11,0,0.4,tint)
	return root
