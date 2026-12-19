extends Node3D

const Stonework=preload("res://stonework.gd")

func trim(node:Node3D,surface:ArrayMesh,at:Vector3,yaw:float):
	var cut:=MeshInstance3D.new()
	cut.mesh=surface
	cut.position=at
	cut.rotation.y=yaw
	node.add_child(cut)

const TILE = 5.0
var STONE = [0x38404f, 0x41485a, 0x39465a, 0x475160, 0x3b4853, 0x424758]
const GOLD = 0xc9954e
const FIRE = 0xffb552
const ICE = 0x61ecff
var gate: Node3D
var bell: Node3D
var purse: Node3D
var relic:Node3D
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
		if rgb in [GOLD,0xc8d9e4,0x947555]:
			mat.metallic=0.65
			mat.roughness=0.29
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
		cube.material = masonry(key)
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

func _process(dt: float):
	tick_foe_anims(dt)
	var t := Time.get_ticks_msec() * 0.001
	if is_instance_valid(beacon):beacon.position.y=1.7+sin(t*1.88)*0.058
	for i in frost_lights.size():
		frost_lights[i].position.y=0.45+0.28*absf(sin(t*1.9+i*0.7))
	if is_instance_valid(square_guest):
		square_guest.rotation.y=0.78+sin(t*0.5)*0.26
	for m in motes:
		if not is_instance_valid(m):continue
		var ph:float=m.get_meta("phase")
		var sp:float=m.get_meta("speed")
		m.position.y += mote_dir * sp * dt
		if m.position.y < 0.25: m.position.y = 3.85
		elif m.position.y > 3.9: m.position.y = 0.3
		m.position.x = float(m.get_meta("base_x")) + sin(t*0.9 + ph)*0.24
		m.position.z = float(m.get_meta("base_z")) + cos(t*0.7 + ph)*0.24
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
var motes: Array[Node3D] = []
var mote_dir: float = -1.0

func wall_dir_for(x:int,y:int,prefer:Array=[1,0,3,2])->int:
	for i in prefer:
		var d:Vector3=WALL_DIR[i]
		var nx:=x+int(d.x)
		var ny:=y+int(d.z)
		if ny>=0 and ny<row_data.size() and nx>=0 and nx<row_data[ny].length() and row_data[ny][nx]=="#":
			return i
	return prefer[0]

func spawn_atmosphere(depth:int,bells:int):
	motes.clear()
	if DisplayServer.get_name()=="headless":return
	var zone:=int(ceil(depth/4.0))
	var thaw:float=clampf(float(bells)/20.0,0.0,1.0)
	var town_color:Color=Color("d6eeff").lerp(Color("ffe196"),thaw)
	var tint:int=[town_color.to_rgba32()>>8, 0x9ce2ff, 0x67d2ff, 0xc39cff, 0xff8d3b, 0xd8f0ff][zone]
	mote_dir = 1.0 if (zone in [3,4] or (depth==0 and bells>=14)) else -1.0
	var count := 68 if depth==0 else 38
	var span := 58.0 if depth==0 else 42.0
	for i in count:
		var p := Vector3(rng.randf_range(3.0,span), rng.randf_range(0.35,3.85), rng.randf_range(3.0,span))
		var sz := Vector3(0.022,0.068,0.022) if zone==2 else Vector3.ONE*rng.randf_range(0.024,0.056)
		var m := box(self,p,sz,tint,true)
		m.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		m.set_meta("phase",rng.randf()*TAU)
		m.set_meta("speed",rng.randf_range(0.24,0.72) if depth==0 else rng.randf_range(0.22,0.68))
		m.set_meta("base_x",p.x)
		m.set_meta("base_z",p.z)
		motes.append(m)

func sign_at(stall:Node3D,word:String):
	var plaque:=Vector3(0,2.24,.11)
	for n in 3:
		var shape:=SphereMesh.new()
		shape.radius=.5
		shape.height=1
		var panel:=part(stall,shape,plaque+Vector3.BACK*.018*n,[0x351e1a,0xc59751,0x362428][n])
		panel.scale=Vector3(1.49-n*.06,.49-n*.047,.07)
	for side in [-1,1]:
		cylinder(stall,plaque+Vector3(.43*side,.32,0),.016,.016,.36,GOLD)
	var signpost:=Label3D.new()
	signpost.text="  ".join(word.split(""))
	var font:=SystemFont.new()
	font.font_names=PackedStringArray(["Georgia","Garamond"])
	font.font_weight=700
	signpost.font=font
	signpost.font_size=82
	signpost.position=plaque+Vector3.BACK*.087
	signpost.pixel_size=.00188
	signpost.outline_size=2
	signpost.modulate=Color("ffe4a4")
	stall.add_child(signpost)

func standard(p:Vector3,yaw:float,zone:int):
	var axis:=Basis(Vector3.UP,yaw)
	var cloth:int=[0x7f2834,0x7f2834,0x14494c,0x5b3067,0x672626,0x214683][zone]
	var top:=p+axis*Vector3(0,3.08,0.23)
	solid(top,Vector3(1.22,0.069,0.09),GOLD,yaw)
	for edge in [-0.54,0.54]:
		solid(top+axis*Vector3(edge,0,0),Vector3(0.13,0.13,0.12),GOLD,yaw,PI/4)
	for i in range(-4,5):
		var h:=1.93-absf(i)*0.105
		var hem:=top+axis*Vector3(i*0.097,-h,sin(i*1.4)*0.022)
		solid(hem+Vector3.UP*(h/2),Vector3(0.098,h,0.041),GOLD if abs(i)==4 else cloth,yaw)
		solid(hem,Vector3(0.1,0.048,0.043),GOLD,yaw)
	var badge:=top+axis*Vector3(0,-0.78,0.062)
	solid(badge,Vector3(0.43,0.43,0.032),GOLD,yaw,PI/4)
	solid(badge+axis*Vector3(0,0,0.026),Vector3(0.32,0.32,0.034),cloth,yaw,PI/4)
	for i in zone:
		solid(badge+axis*Vector3(0.071*(i-0.5*(zone-1)),0,0.055),Vector3(0.034,0.24-absf(i-0.5*(zone-1))*0.057,0.025),GOLD,yaw)
	for y in [0.32,-0.32]:
		solid(badge+Vector3.UP*y,Vector3(0.12,0.12,0.03),GOLD,yaw,PI/4)

func make(rows: Array, depth: int, kind:int, facts:Dictionary):
	hero_index=clampi(int(facts.get("look",0)),0,10)
	prepare_stone()
	rng.seed = 412+depth
	var zone := int(ceil(depth/4.0))
	var palette := [0x593d36,0x39465a,0x24515a,0x574870,0x61423e,0x566880]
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
					if mark in ["K","B","~"] or (depth>0 and mark=="." and (x*3+y*7+i+depth)%7==0):
						standard(edge,-PI/2*i,zone)
					if depth==0:
						trim(self,Stonework.new().facade((x+y+i)%3),edge,-PI/2*i)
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
					if depth==0:trim(self,Stonework.new().arch(),edge,-PI/2*i)
					else:arch(edge,-PI/2*i)
			if depth>0 and mark in ["J","S","B","L","V"]:
				lamp(p+Vector3(-1.87,0,-1.82))
			if depth==0:
				if kind>=0:
					resident(mark,p,x,y)
					if mark=="M":
						town_tree(p,facts)
					elif mark in ["G","N","W","Y","V"]:
						town_district(mark,p,x,y)
				elif mark=="~" and x==2 and y==1:
					lamp(p+Vector3(-1.11,0,-0.69))
					lamp(p+Vector3(1.11,0,-0.69))
				continue
			if mark in ["Q","W","Z","N"]:story_place(p,mark,depth,facts)
			if mark in ["B","K","U","J","S"]:district(p,zone,mark)
			if mark=="F":
				alcove(p,x,y,depth)
			if mark=="U":
				var pos := p+Vector3(-1.65,0,1.52)
				hearth=anchor(pos)
				if prop_model("prop_hearth",self,pos,1.58,0.4):
					for i in 5:
						cylinder(hearth,Vector3(sin(i)*0.16,1.38,cos(i)*0.16),0.13,0,0.48+0.08*i,FIRE,true)
				else:
					cylinder(self,pos+Vector3.UP*0.5,0.35,0.21,1,0x604536)
					cylinder(self,pos+Vector3.UP,0.23,0.56,0.32,GOLD)
					for i in 6:
						cylinder(hearth,Vector3(sin(i)*0.24,1.42,cos(i)*0.24),0.17,0,0.57+0.1*i,FIRE,true)
				var fire := OmniLight3D.new()
				fire.light_color=Color("ff974e")
				fire.light_energy=5
				fire.position.y=1.8
				hearth.add_child(fire)
			if mark in ["D","R","C"]:
				var altar := p+Vector3(-1.55,0,1.55)
				if mark=="R":
					mirror(altar)
				elif mark=="D":
					if not prop_model("prop_riddle_altar",self,altar,1.95,0.65):
						cylinder(self,altar+Vector3.UP*0.7,0.35,0.29,1.4,0x594457)
						var gem := box(self,altar+Vector3.UP*1.8,Vector3(0.35,0.35,0.35),GOLD,true)
						gem.rotation=Vector3(0.6,0.2,0.7)
					glow_at(altar+Vector3.UP*1.8,GOLD,1.4,3.4)
				else:
					cylinder(self,altar+Vector3.UP*0.7,0.35,0.29,1.4,0x594457)
					var gem := box(self,altar+Vector3.UP*1.8,Vector3(0.35,0.35,0.35),0xe5414f,true)
					gem.rotation=Vector3(0.6,0.2,0.7)
			if mark=="K":
				warden=anchor(p)
				watcher=creature(kind,depth)
				watcher.reparent(warden,false)
				for j in 2:
					var seal := TorusMesh.new()
					seal.inner_radius=0.71+j*0.18
					seal.outer_radius=seal.inner_radius+0.026
					part(warden,seal,Vector3.UP*0.013,0xbd4a28,true)
				lamp(p+Vector3(-1.85,0,1.83))
				glow_at(p+Vector3(1.8,2,0),0x96cfff,3.2,4.3)
			if mark in ["S","L"]:
				chain(p+Vector3(-1.32,0,0))
				prop_model("prop_lift_cage",self,p+Vector3(-1.62,-0.68,0),3.1,PI/2)
			if mark=="S":
				for j in 5:
					solid(p+Vector3(-0.62-j*0.37,0.11*j,0),Vector3(0.4,0.25,2.55),0x667584)
			if mark=="J":
				cylinder(self,p+Vector3(-1.29,2.8,1.86),0.05,0.05,2.75,GOLD)
				cylinder(self,p+Vector3(-1.29,1.35,1.86),0.15,0.075,0.28,FIRE,true)
				glow_at(p+Vector3(-1.29,2.4,1.42),0xffca89,1.3,4)
			if mark=="G":
				gate = anchor(p+Vector3(0,0,-2.5))
				if not prop_model("prop_iron_grille",gate,Vector3.ZERO,3.6,0.0):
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
			if mark=="O":
				relic=anchor(p+Vector3(-1.42,0,-1.42))
				if not prop_model("prop_pedestal",relic,Vector3.ZERO,1.12,0.4):
					cylinder(relic,Vector3.UP*0.55,0.34,0.23,1.10,0x424054)
					for height in [0.11,0.92,1.07]:
						cylinder(relic,Vector3.UP*height,0.32,0.32,0.037,GOLD)
				var hue:int=[0xffae35,0x91dcff,0x67ffe1,0xeb7771,0x90b2ff,0xd591ff][(depth-1)%6]
				for j in 2:
					var wheel:=TorusMesh.new()
					wheel.inner_radius=0.283+j*0.06
					wheel.outer_radius=wheel.inner_radius+0.02
					part(relic,wheel,Vector3.UP*1.52,GOLD).rotation=Vector3(1.4,j*1.57,0.31)
				for j in 9:
					var angle:=j*TAU/9
					var point:=Vector3(cos(angle)*0.29,1.52+sin(angle)*0.29,0)
					box(relic,point,Vector3.ONE*0.043,hue,true).rotation.z=angle
				box(relic,Vector3.UP*1.52,Vector3.ONE*0.188,hue,true).rotation=Vector3(0.81,0,0.66)
				glow_at(relic.position+Vector3.UP*1.6,hue,1.1,3)
			if mark=="V":
				var vdir:=wall_dir_for(x,y,[2,1,3,0])
				purse=anchor(p+WALL_DIR[vdir]*1.44)
				purse.rotation.y=-vdir*PI/2
				if not prop_model("prop_chest",purse,Vector3.ZERO,0.92,0.0):
					box(purse,Vector3.UP*0.47,Vector3(1.21,0.76,0.77),0x713736)
					cylinder(purse,Vector3.UP*0.84,0.39,0.39,1.2,0x904834).rotation.z=PI/2
					for strap in [-0.51,0,0.51]:
						cylinder(purse,Vector3(strap,0.84,0),0.403,0.403,0.071,GOLD).rotation.z=PI/2
						box(purse,Vector3(strap,0.475,0),Vector3(0.072,0.8,0.796),GOLD)
					for h in [0.14,0.78]:
						box(purse,Vector3.UP*h,Vector3(1.24,0.062,0.81),GOLD)
					box(purse,Vector3.UP*0.67,Vector3(0.19,0.21,0.851),GOLD)
					box(purse,Vector3.UP*0.67,Vector3(0.068,0.079,0.86),ICE,true)
				glow_at(purse.position+Vector3.UP*1.5,0xffbe64,1.57,3.2)
			if mark=="B":
				var bdir:=wall_dir_for(x,y,[1,0,2,3])
				var offset:Vector3=WALL_DIR[bdir]*1.32
				var obj := anchor(p+offset)
				if not prop_model("prop_bell_plinth",obj,Vector3.ZERO,1.72,-bdir*PI/2):
					cylinder(self,p+offset+Vector3.UP*0.60,0.44,0.31,1.20,0x778493)
					cylinder(obj,Vector3.UP*1.39,0.255,0.13,0.36,0x9eaeb9)
					if mark=="B":
						cylinder(obj,Vector3.UP*1.25,0.30,0.26,0.09,0xc8d9e4)
						cylinder(obj,Vector3.UP*1.54,0.15,0.09,0.13,0xc8d9e4)
						var handle := TorusMesh.new()
						handle.outer_radius = 0.091
						handle.inner_radius = 0.054
						part(obj,handle,Vector3.UP*1.68,GOLD).rotation.z=PI/2
					cylinder(obj,Vector3.UP*1.58,0.05,0.06,0.1,GOLD)
				glow_at(p+offset+Vector3.UP*2.1,0xffdd8f,0.75,4.2)
				bell=obj
	batch()
	spawn_atmosphere(depth,int(facts.get("bells",0)))

static var folk:ImageTexture

func resident_sprite(parent:Node3D,index:int)->bool:
	if not folk:
		var art:=Image.load_from_file(ProjectSettings.globalize_path("res://townsfolk.png"))
		if not art or art.is_empty():return false
		art.generate_mipmaps()
		folk=ImageTexture.create_from_image(art)
	var actor:=Sprite3D.new()
	actor.texture=folk
	actor.region_enabled=true
	var size:=folk.get_size()/Vector2(4,2)
	var height:=1.87 if index in [0,2,5] else 1.75
	actor.region_rect=Rect2(Vector2(index%4,floori(index/4.0))*size+Vector2(8,2),size-Vector2(16,4))
	actor.pixel_size=height/(size.y-4)
	actor.position.y=height*0.5
	actor.billboard=BaseMaterial3D.BILLBOARD_FIXED_Y
	actor.alpha_cut=SpriteBase3D.ALPHA_CUT_OPAQUE_PREPASS
	actor.texture_filter=BaseMaterial3D.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	parent.add_child(actor)
	parent.set_meta("citizen",true)
	return true

# Repeated encounters and trips home share imported meshes, skins and clips.
static var models:Dictionary={}
func actor_for(key:String,path:String)->Node3D:
	if models.has(key):
		var cached:PackedScene=models[key]
		models.erase(key)
		models[key]=cached
		return cached.instantiate()
	var doc:=GLTFDocument.new()
	var data:=GLTFState.new()
	if doc.append_from_file(path,data)!=OK:return null
	var actor:=doc.generate_scene(data) as Node3D
	if actor:
		var packed:=PackedScene.new()
		for node in actor.find_children("*","Node",true,false):
			node.owner=actor
		if packed.pack(actor)==OK:
			if models.size()>=12:models.erase(models.keys()[0])
			models[key]=packed
	return actor

func prop_model(key:String,parent:Node3D,pos:Vector3,target_h:float,yaw:float=0.0)->Node3D:
	if OS.get_cmdline_user_args().has("--standins"):return null
	var path:=ProjectSettings.globalize_path("res://../.private/"+key+".glb")
	if not FileAccess.file_exists(path):return null
	var actor:=actor_for(key,path)
	if not actor:return null
	var holder:=Node3D.new()
	parent.add_child(holder)
	holder.position=pos
	holder.rotation.y=yaw
	holder.add_child(actor)
	var bounds:=AABB()
	for node in actor.find_children("*","MeshInstance3D",true,false):
		var bb:AABB=actor.global_transform.affine_inverse()*node.global_transform*node.get_aabb()
		bounds=bounds.merge(bb) if bounds.has_volume() else bb
	if bounds.has_volume() and bounds.size.y>0.01:
		var factor:=target_h/bounds.size.y
		actor.scale=Vector3.ONE*factor
		actor.position=Vector3(-bounds.get_center().x*factor,-bounds.position.y*factor,-bounds.get_center().z*factor)
	return holder

const HEAD_SCALE := {
	"local0": 0.62, "local1": 0.62, "npc_vex": 0.66, "local2": 0.68,
	"local5": 0.70, "pip": 0.72, "npc_bram": 0.72, "alley_rogue": 0.76,
	"fighter": 0.82, "regis": 0.86, "alyssa": 0.90, "wizard": 0.90, "orinda": 0.92,
	"urban_footpad": 1.10, "urban_cutpurse": 1.18, "urban_cultist": 1.18,
	"urban_watchman": 1.20, "hero_psion": 1.22,
}

func normalize_head_scale(actor: Node3D, key: String):
	var hs: float = float(HEAD_SCALE.get(key, 1.0))
	if absf(hs - 1.0) < 0.01:
		return
	var skels := actor.find_children("*", "Skeleton3D", true, false)
	if skels.is_empty():
		return
	var head_names: Array[String] = []
	for s_node in skels:
		var skel: Skeleton3D = s_node as Skeleton3D
		for bi in skel.get_bone_count():
			var bname: String = skel.get_bone_name(bi)
			var low: String = bname.to_lower()
			if "head" in low and "end" not in low and "top" not in low:
				var rest := skel.get_bone_rest(bi)
				rest.basis = rest.basis.scaled(Vector3.ONE * hs)
				skel.set_bone_rest(bi, rest)
				skel.set_bone_pose_scale(bi, Vector3.ONE * hs)
				head_names.append(low)
				break
	if head_names.is_empty():
		return
	for p_node in actor.find_children("*", "AnimationPlayer", true, false):
		var player: AnimationPlayer = p_node as AnimationPlayer
		for aname in player.get_animation_list():
			var anim: Animation = player.get_animation(aname)
			if not anim:
				continue
			for ti in range(anim.get_track_count() - 1, -1, -1):
				if anim.track_get_type(ti) == Animation.TYPE_SCALE_3D:
					var tp: String = str(anim.track_get_path(ti)).to_lower()
					for hn in head_names:
						if hn in tp:
							anim.remove_track(ti)
							break

func model(key: String, p: Vector3) -> Node3D:
	var root := anchor(p)
	var path := ProjectSettings.globalize_path("res://../.private/"+key+".glb")
	if FileAccess.file_exists(path) and not OS.get_cmdline_user_args().has("--standins"):
		var actor:=actor_for(key,path)
		if actor:
			root.add_child(actor)
			normalize_head_scale(actor, key)
			var players:=actor.find_children("*","AnimationPlayer",true,false)
			if not players.is_empty():root.set_meta("player",players[0])
			return root
	if (key.begins_with("local") or key=="pip") and resident_sprite(root,6 if key=="pip" else int(key.right(1))):
		return root
	# Public stand-ins are simple board pieces with a contrasting face marker.
	if not key.begins_with("saint"):
		var suit:=Cast.new()
		root.add_child(suit)
		suit.citizen(key)
		root.set_meta("citizen",true)
		return root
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

const Cast = preload("res://cast.gd")
var people: Dictionary={}
var fountain_wall := -1
var feature := Vector3.ZERO
var frost_lights: Array[Node3D]=[]
var watcher:Node3D
var square_guest:Node3D
const HOSTS = ["I","H","P","A","S","M"]
const WALL_DIR = [Vector3.FORWARD,Vector3.RIGHT,Vector3.BACK,Vector3.LEFT]

func resident(mark:String,p:Vector3,gx:int=0,gy:int=0):
	var slot:=HOSTS.find(mark)
	if slot<0:return
	var dir:int=wall_dir_for(gx,gy,[0,3,1,2] if slot==0 else ([0,1,3,2] if slot==1 else ([3,0,2,1] if slot==2 else ([1,0,2,3] if slot==3 else [2,1,3,0]))))
	var out:Vector3=WALL_DIR[dir]
	var side:=out.cross(Vector3.UP)
	var spot:=p+out*1.69
	if mark=="M":
		spot=p+Vector3(-1.37,0,-1.39)
	if mark=="S":
		spot+=side*1.17
		well(p+out*1.57-side*0.49)
	var person:=model("local"+str(slot),spot)
	person.look_at(p,Vector3.UP,true)
	people[mark]=person
	if person.has_meta("player"):
		var player:AnimationPlayer=person.get_meta("player")
		for clip in player.get_animation_list():
			if "Idle" in clip:
				player.get_animation(clip).loop_mode=Animation.LOOP_LINEAR
				player.play(clip)
				player.seek(slot*0.2,true)
				break
	elif not person.has_meta("citizen"):
		oval_hat(person,slot)
	if mark=="M":square_guest=person
	cylinder(self,spot+Vector3.UP*0.012,0.46,0.42,0.02,0x2b1c21)
	var front:=spot-out*0.54
	if slot<4:
		var stall:=anchor(front)
		stall.rotation.y=-dir*PI/2
		box(stall,Vector3.UP*0.38,Vector3(2.26,0.74,0.43),0x523525)
		for i in 9:
			box(stall,Vector3(i*0.244-0.98,0.39,0.229),Vector3(0.221,0.63,0.042),0x764b31 if i%2==0 else 0x644127)
		for y in [0.12,0.75,0.82]:
			box(stall,Vector3.UP*y,Vector3(2.35,0.055,0.54),0x8b552e if y!=0.75 else GOLD)
		for sign in [-1.0,1.0]:
			var corner:=Vector3(sign*1.14,0,0)
			cylinder(stall,corner+Vector3.UP*1.47,0.06,0.059,2.94,0x63401f)
			cylinder(stall,corner+Vector3.UP*2.08,0.101,0.1,0.21,GOLD)
		var color:int=[0x91353a,0x3b5966,0x417453,0x633e67][slot]
		trim(stall,Stonework.new().awning(Color.hex(color*256+255)),Vector3.ZERO,0)
		for j in 4:
			var coin:=Vector3(-0.91+j*0.131,0.86,0)
			if slot==3:
				cylinder(stall,coin+Vector3.UP*0.016*j,0.061,0.061,0.032*(j+1),GOLD)
			elif slot==2:
				cylinder(stall,coin+Vector3.UP*0.098,0.052,0.066,0.18,0x467274)
				cylinder(stall,coin+Vector3.UP*0.22,0.031,0.025,0.083,GOLD)
			else:
				var h:=0.12+j%3*0.071
				cylinder(stall,coin+Vector3.UP*h/2,0.046,0.046,h,0xffe5ae)
				cylinder(stall,coin+Vector3.UP*(h+0.058),0.031,0,0.11,FIRE,true)
		for j in 3:
			box(stall,Vector3(0.8,0.891+j*0.09,0),Vector3(0.41,0.082,0.35),0x512939 if j!=1 else 0x264743).rotation.y=0.14*j
		sign_at(stall,["INN","SHRINE","SHOP","BANK"][slot])
		glow_at(front+Vector3.UP*1.97+side*.72,0xffd095,0.62,2.4)
		glow_at(spot+Vector3.UP*1.9+out*.38-side*.62,0xa3d8ff,1.16,1.9)

func town_district(mark:String,p:Vector3,x:int,y:int):
	var dir:=wall_dir_for(x,y,[0,1,2,3])
	var out:Vector3=WALL_DIR[dir]
	var spot:=p+out*1.45
	if mark=="G":
		# Town Watchpost: sculpted curfew lantern & alarm bell post + Captain Bram
		var stall:=anchor(p+out*1.15)
		stall.rotation.y=-dir*PI/2
		box(stall,Vector3.UP*0.42,Vector3(2.1,0.82,0.45),0x293b52)
		trim(stall,Stonework.new().awning(Color("274469")),Vector3.ZERO,0)
		sign_at(stall,"WATCH")
		if not prop_model("prop_watch_post",self,p-out*1.15+Vector3(1.28,0,0),2.75,-dir*PI/2):
			lamp(p-out*1.2+Vector3(1.2,0,0))
		else:
			glow_at(p-out*1.15+Vector3(1.28,2.15,0),0xffc872,3.4,5.4)
		var bram:=model("npc_bram",p+out*1.75)
		bram.look_at(p,Vector3.UP,true)
		play_pose(bram,"Idle")
		people["G"]=bram
	elif mark=="N":
		# Bell-Ringer's Row: hanging bronze handbells, frost lanterns & Widow Martha
		for i in 5:
			var q:=p+Vector3((i-2)*0.75,3.05,0)
			cylinder(self,q,0.015,0.015,0.65,0x6e4b32)
			cylinder(self,q+Vector3.DOWN*0.42,0.14,0.08,0.22,GOLD)
		var martha:=model("npc_martha",p+out*1.45)
		martha.look_at(p,Vector3.UP,true)
		play_pose(martha,"Idle")
		people["N"]=martha
		glow_at(p+Vector3.UP*2.2,0xa8e0ff,1.8,4.2)
	elif mark=="W":
		# Frozen Canal: dark reflective ice water channel & stone balustrade
		var water:=box(self,p+Vector3(0,0.015,0),Vector3(4.6,0.03,2.2),0x164c62,true)
		water.material_override=paint(0x164c62).duplicate()
		water.material_override.metallic=0.55
		water.material_override.roughness=0.14
		for s in [-1.0,1.0]:
			solid(p+Vector3(0,0.45,s*1.28),Vector3(4.7,0.16,0.2),0x5a6874)
		glow_at(p+Vector3.UP*1.2,ICE,2.2,4.6)
	elif mark=="Y":
		# Guild Alley: rain barrels, dim amber lantern & Vex
		for j in 3:
			var bp:=p+Vector3(-1.4+j*0.52,0.42,1.35-(j%2)*0.45)
			cylinder(self,bp,0.25,0.23,0.84,0x523426)
			cylinder(self,bp+Vector3.UP*0.18,0.26,0.26,0.05,0x332b2d)
		var vex:=model("npc_vex",p+out*1.32)
		vex.look_at(p,Vector3.UP,true)
		play_pose(vex,"Idle")
		people["Y"]=vex
		glow_at(p+Vector3(-1.2,1.8,1.2),0xff9e44,1.6,3.8)
	elif mark=="V":
		# Collector's Stronghouse: sculpted stone-arch iron vault door & brass lockwheel
		var door:=anchor(p+out*2.18)
		door.rotation.y=-dir*PI/2
		if not prop_model("prop_vault_door",door,Vector3.ZERO,2.95,0.0):
			box(door,Vector3.UP*1.35,Vector3(1.85,2.7,0.24),0x302935)
			for row in 3:
				box(door,Vector3(0,0.55+row*0.8,0.14),Vector3(1.78,0.1,0.06),GOLD)
		glow_at(p+Vector3.UP*2.1,0xffb85c,2.1,4.4)

func oval_hat(person:Node3D,slot:int):
	cylinder(person,Vector3.UP*1.31,0.38,0.36,0.08,0x503441)
	cylinder(person,Vector3.UP*1.46,0.28,0.15,0.24,[0xa14336,0x295b71,0x326b59,0x8a6239,0x393e5b,0x714058][slot])

func well(p:Vector3):
	if not prop_model("prop_wellhead",self,p,2.35,0.25):
		for j in 4:
			for i in 14:
				var a:float=(i+0.5*(j%2))*TAU/14
				solid(p+Vector3(sin(a)*0.65,j*0.184+0.092,cos(a)*0.65),Vector3(0.286,0.175,0.195),0x777270 if j<3 else 0xae9360,a)
		cylinder(self,p+Vector3.UP*0.56,0.56,0.56,0.06,0x23637a,true)
		for x in [-0.64,0.64]:
			cylinder(self,p+Vector3(x,1.44,0),0.06,0.063,1.56,0x6c4c31)
		cylinder(self,p+Vector3.UP*2.2,0.085,0.085,1.64,0x865527).rotation.z=PI/2
		cylinder(self,p+Vector3.UP*1.45,0.019,0.019,1.5,GOLD)
	glow_at(p+Vector3.UP*0.92,ICE,2.2,3.0)

func alcove(p:Vector3,x:int,y:int,depth:int):
	for i in [1,0,3,2]:
		var d:Vector3=WALL_DIR[i]
		if row_data[y+int(d.z)][x+int(d.x)]=="#":
			fountain_wall=i
			break
	assert(fountain_wall>=0)
	var out:Vector3=WALL_DIR[fountain_wall]
	feature=p+out*2.29
	var mount:=anchor(feature)
	mount.rotation.y=-PI/2*fountain_wall
	# The relief faces local +Z. Set its rear inside the stone jamb.
	var saint:=model("saint"+str((depth-1)%14),Vector3.ZERO)
	saint.reparent(mount,false)
	var bounds:=AABB()
	for node in saint.find_children("*","MeshInstance3D",true,false):
		var bb:AABB=saint.global_transform.affine_inverse()*node.global_transform*node.get_aabb()
		bounds=bounds.merge(bb) if bounds.has_volume() else bb
	var factor:=minf(2.12/maxf(0.1,bounds.size.y),2.2/maxf(0.1,bounds.size.x))
	saint.scale=Vector3.ONE*factor
	saint.position=Vector3(-bounds.get_center().x*factor,0.42-bounds.position.y*factor,-0.105-bounds.position.z*factor)
	box(mount,Vector3(0,1.46,0),Vector3(2.75,2.92,0.185),0x203641)
	for j in 15:
		var angle:=PI*(j-7)/15
		var brick:=box(mount,Vector3(1.24*sin(angle),2.04+1.18*cos(angle),0.14),Vector3(0.25,0.26,0.38),GOLD if j%4==3 else 0x485c6a)
		brick.rotation.z=-angle
	for s in [-1,1]:
		var edge:=Vector3(s*1.25,0,0.16)
		cylinder(mount,edge+Vector3.UP*1.03,0.116,0.125,2.06,0x546771)
		for h in [0.16,1.89,2.03]:
			cylinder(mount,edge+Vector3.UP*h,0.165,0.173,0.11,GOLD)
	for j in 3:
		var lip:=cylinder(mount,Vector3(0,0.075+j*0.139,0.28),1.31-j*0.076,1.31-j*0.076,0.14,GOLD if j==1 else 0x536975)
		lip.scale.z=0.68
	cylinder(mount,Vector3(0,0.426,0.29),1.09,1.07,0.025,0x236a7e,false).scale.z=0.68
	for i in 18:
		var drop:=box(mount,Vector3(sin(i*1.24)*0.75,0.45,0.91+0.13*cos(i)),Vector3(0.016,0.045,0.016),ICE,true)
		frost_lights.append(drop)
	glow_at(p+Vector3.UP*2.4,0x7ae4ff,1.35,4)
	glow_at(feature-out*0.9+Vector3.UP*0.61,0x389aca,0.9,2.7)

var hero_index:=0
var animated_foes: Array[Dictionary] = []
var foe_anim_t: float = 0.0
const HEIGHTS=[1.42,1.32,1.79,1.5,1.76,1.94,1.83,1.52,1.74,1.97,1.91,2.04,1.76,1.90,1.57,.76,1.15,1.75,1.0,1.55,1.72,1.78,1.68]

func foe_archetype(kind: int, level: int) -> String:
	if kind in [15, 18]: return "skitter"
	if kind == 16: return "prowl"
	if kind in [4, 13, 14]: return "flyer"
	if kind in [5, 9, 10, 11]: return "brute"
	if kind in [8, 12, 17, 22]: return "undead"
	if kind in [2, 3, 6, 21] or (kind == 0 and level == 20): return "guard"
	return "trickster"

func register_foe_anim(figure: Node3D, visual: Node3D, kind: int, level: int):
	var arch := foe_archetype(kind, level)
	figure.set_meta("archetype", arch)
	var speed: float = float({"skitter": 1.65, "prowl": 1.25, "flyer": 1.15, "brute": 0.62, "undead": 0.78, "trickster": 1.38, "guard": 0.92}.get(arch, 1.0))
	if figure.has_meta("player"):
		var player: AnimationPlayer = figure.get_meta("player")
		player.speed_scale = speed
	animated_foes.append({
		"root": figure,
		"vis": visual,
		"base_y": visual.position.y,
		"base_x": visual.position.x,
		"arch": arch,
		"phase": float(kind) * 1.17 + float(level) * 0.31,
	})

func foe_attack_choreo(figure: Node3D, facing: Vector3):
	if not is_instance_valid(figure):
		return
	var arch: String = str(figure.get_meta("archetype", "trickster"))
	var base: Vector3 = figure.position
	var side: Vector3 = facing.cross(Vector3.UP)
	var dist: float = 0.75 if float(figure.get_meta("height", 1.65)) < 1.3 else 1.04
	var tw := figure.create_tween()
	match arch:
		"skitter":
			tw.tween_property(figure, "position", base - facing * (dist * 0.9) + Vector3.UP * 0.34, 0.14).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
			tw.tween_property(figure, "position", base - facing * (dist * 1.05), 0.08)
			tw.tween_property(figure, "position", base, 0.24)
		"flyer":
			tw.tween_property(figure, "position", base + Vector3.UP * 0.42 + facing * 0.18, 0.12)
			tw.tween_property(figure, "position", base - facing * (dist * 1.12) + Vector3.UP * 0.10, 0.14).set_trans(Tween.TRANS_CUBIC)
			tw.tween_property(figure, "position", base, 0.28)
		"brute":
			tw.tween_property(figure, "position", base + facing * 0.16 + Vector3.UP * 0.12, 0.15)
			tw.tween_property(figure, "position", base - facing * (dist * 0.95) - Vector3.UP * 0.05, 0.12).set_trans(Tween.TRANS_EXPO).set_ease(Tween.EASE_IN)
			tw.tween_property(figure, "position", base, 0.32)
		"undead":
			tw.tween_property(figure, "position", base + side * 0.22 - facing * (dist * 0.5), 0.12)
			tw.tween_property(figure, "position", base - facing * (dist * 1.05), 0.12)
			tw.tween_property(figure, "position", base, 0.28)
		"prowl":
			tw.tween_property(figure, "position", base - Vector3.UP * 0.08 + facing * 0.14, 0.10)
			tw.tween_property(figure, "position", base - facing * (dist * 1.18) + Vector3.UP * 0.18, 0.14).set_trans(Tween.TRANS_QUAD)
			tw.tween_property(figure, "position", base, 0.28)
		"trickster":
			tw.tween_property(figure, "position", base - side * 0.24 - facing * (dist * 0.4), 0.09)
			tw.tween_property(figure, "position", base + side * 0.14 - facing * (dist * 1.0), 0.11)
			tw.tween_property(figure, "position", base, 0.26)
		_:
			tw.tween_property(figure, "position", base - facing * dist, 0.20)
			tw.tween_property(figure, "position", base, 0.28)

func tick_foe_anims(delta: float):
	if animated_foes.is_empty():
		return
	foe_anim_t += delta
	for i in range(animated_foes.size() - 1, -1, -1):
		var e: Dictionary = animated_foes[i]
		var root: Node3D = e.root
		var vis: Node3D = e.vis
		if not is_instance_valid(root) or not is_instance_valid(vis):
			animated_foes.remove_at(i)
			continue
		if not root.visible:
			continue
		var t: float = foe_anim_t + float(e.phase)
		var by: float = float(e.base_y)
		var bx: float = float(e.base_x)
		match str(e.arch):
			"skitter":
				vis.position.x = bx + sin(t * 7.2) * 0.065
				vis.position.y = by + absf(sin(t * 7.2)) * 0.03
				vis.rotation.z = sin(t * 7.2) * 0.08
			"prowl":
				vis.position.y = by + sin(t * 3.2) * 0.025
				vis.rotation.x = 0.06 + sin(t * 2.4) * 0.05
			"flyer":
				vis.position.y = by + 0.16 + sin(t * 3.1) * 0.11
				vis.rotation.z = sin(t * 1.9) * 0.10
				vis.rotation.x = sin(t * 3.1) * 0.06
			"brute":
				vis.position.y = by + absf(sin(t * 1.5)) * 0.03
				vis.rotation.z = sin(t * 1.5) * 0.07
			"undead":
				vis.rotation.z = 0.10 + sin(t * 2.1) * 0.06
				vis.rotation.y = sin(t * 4.8) * 0.06
			"trickster":
				vis.position.y = by + absf(sin(t * 5.0)) * 0.045
				vis.rotation.y = sin(t * 3.6) * 0.12
			"guard":
				vis.rotation.x = sin(t * 2.2) * 0.035

func add_kobold_crown(root:Node3D,height:float):
	var crown:=anchor(Vector3.UP*(height+0.02))
	crown.reparent(root,false)
	var band:=TorusMesh.new()
	band.outer_radius=0.19
	band.inner_radius=0.15
	part(crown,band,Vector3.ZERO,GOLD,true).rotation.x=PI/2
	for j in 5:
		var a:=j*TAU/5.0
		cylinder(crown,Vector3(cos(a)*0.16,0.11,sin(a)*0.16),0.045,0.005,0.22,GOLD,true)
	glow_at(Vector3.UP*(height+0.3),0xffd978,1.2,2.4)

func creature(kind:int,level:int)->Node3D:
	var key:String
	if kind==0 and level==20:
		key="kobold_king"
	elif kind==7:
		key=["fighter","wizard","alyssa","orinda","regis","alley_rogue","hero_barbarian","hero_bell_knight","hero_ranger","hero_psion","hero_bard"][clampi(hero_index,0,10)]
	elif kind>=19:
		key=["urban_cutpurse","urban_footpad","urban_watchman","urban_cultist"][(kind-19)%4]
	else:
		key="beast"+str(kind)
	if not OS.get_cmdline_user_args().has("--standins") and FileAccess.file_exists(ProjectSettings.globalize_path("res://../.private/"+key+".glb")):
		var figure:=model(key,Vector3.ZERO)
		if figure.has_meta("player"):
			var player:AnimationPlayer=figure.get_meta("player")
			if kind==7:
				figure.set_meta("double",true)
				for piece in figure.find_children("*","MeshInstance3D",true,false):
					for surface in piece.mesh.get_surface_count():
						var mat=piece.get_active_material(surface)
						if mat is StandardMaterial3D:
							var ghost=mat.duplicate()
							ghost.albedo_color=Color("85a4e0")
							ghost.emission_enabled=true
							ghost.emission=Color("122038")
							piece.set_surface_override_material(surface,ghost)
			else:
				figure.set_meta("beast",true)
				var visual:Node3D=figure.get_child(0)
				var pieces:=visual.find_children("*","MeshInstance3D",true,false)
				if not pieces.is_empty():
					var piece:MeshInstance3D=pieces[0]
					var bounds:=piece.mesh.get_aabb()
					var target_h:float=HEIGHTS[mini(kind,HEIGHTS.size()-1)]
					figure.set_meta("height",target_h)
					var ratio:float=target_h/maxf(.01,bounds.size.y)
					if kind in [14,15,16,18]:ratio=minf(ratio,2.03/bounds.size.z)
					visual.scale*=ratio
					visual.position.y-=bounds.position.y*ratio
				if kind==0 and level==20 and key!="kobold_king":
					add_kobold_crown(figure,HEIGHTS[0])
			for clip in player.get_animation_list():
				if "Idle" in clip or clip.begins_with("01_"):
					player.get_animation(clip).loop_mode=Animation.LOOP_LINEAR
					player.play(clip)
					player.advance(0.0)
					break
			if figure.get_child_count()>0 and figure.get_child(0) is Node3D:
				register_foe_anim(figure, figure.get_child(0) as Node3D, kind, level)
			return figure
		figure.queue_free()
	if kind>=19:
		var urban:=Cast.new()
		add_child(urban)
		urban.citizen(["local4","local0","local2","local5"][(kind-19)%4])
		urban.set_meta("height",HEIGHTS[mini(kind,HEIGHTS.size()-1)])
		return urban
	var body:=Cast.new()
	add_child(body)
	body.make(kind,level)
	if kind==0 and level==20:
		add_kobold_crown(body,1.5)
	return body
static var grain:ImageTexture
static var relief:ImageTexture
var beacon:Node3D
var lost_boy:Node3D
var witness:Vector3

# Tileable colour and relief textures. One shared pair, no disk cache.
func prepare_stone():
	if grain or DisplayServer.get_name()=="headless":return
	var noise:=FastNoiseLite.new()
	noise.seed=1929
	noise.frequency=0.069
	noise.fractal_octaves=5
	var img:=noise.get_seamless_image(256,256,false,false,0.2)
	img.convert(Image.FORMAT_RGB8)
	var normal:=img.duplicate() as Image
	normal.bump_map_to_normal_map(2.4)
	normal.generate_mipmaps()
	relief=ImageTexture.create_from_image(normal)
	for y in 256:
		for x in 256:
			var v:=img.get_pixel(x,y).r
			img.set_pixel(x,y,Color.WHITE*(0.68+v*0.51))
	img.generate_mipmaps()
	grain=ImageTexture.create_from_image(img)

func masonry(key:int)->StandardMaterial3D:
	var mat:=paint(key).duplicate() as StandardMaterial3D
	if grain and key!=GOLD:
		mat.uv1_triplanar=true
		mat.uv1_world_triplanar=true
		mat.uv1_scale=Vector3.ONE*0.4
		mat.albedo_texture=grain
		mat.normal_enabled=true
		mat.normal_texture=relief
		mat.normal_scale=0.45
	return mat

func mirror(p:Vector3):
	if prop_model("prop_mirror",self,p,2.35,0.75):
		glow_at(p+Vector3.UP*1.75,ICE,1.6,3.8)
		return
	var disc:=anchor(p+Vector3.UP*1.91)
	disc.rotation.y=2.3
	for j in 2:
		var ring:=TorusMesh.new()
		ring.outer_radius=0.62-0.07*j
		ring.inner_radius=ring.outer_radius-0.046
		part(disc,ring,Vector3.ZERO,GOLD if j==0 else ICE,j==1).rotation.x=PI/2
	cylinder(disc,Vector3.ZERO,0.52,0.52,0.04,0x24334b).rotation.x=PI/2

func pipe_organ(p:Vector3,h:float=2.2):
	if prop_model("prop_organ_pipes",self,p,h,0.0):
		return
	for j in 9:
		var ph:=0.73+0.18*absi(j-4)
		var base:=p+Vector3((j-4)*0.155,0,0)
		cylinder(self,base+Vector3.UP*ph*0.5,0.065,0.067,ph,0xa37b54)
		cylinder(self,base+Vector3.UP*ph,0.083,0.097,0.08,GOLD)

func district(p:Vector3,zone:int,mark:String):
	var high:=p+Vector3(0,3.89,0)
	if zone==1:
		for s in [-1,1]:
			var q:=high+Vector3(1.34*s,0,-1.33)
			cylinder(self,q+Vector3.DOWN*0.34,0.025,0.025,0.85,0x684234)
			cylinder(self,q+Vector3.DOWN*0.83,0.235,0.127,0.32,0x917142)
			cylinder(self,q+Vector3.DOWN,0.269,0.211,0.055,GOLD)
			cylinder(self,q+Vector3.DOWN*1.08,0.052,0.052,0.161,GOLD)
	elif zone==2:
		for s in [-1,1]:
			solid(p+Vector3(s*2.02,0.008,0),Vector3(0.39,0.012,4.94),0x126277)
			for k in 2:
				solid(p+Vector3(s*(1.8+0.45*k),0.06,0),Vector3(0.065,0.15,4.94),0x958157)
	elif zone==3:
		for i in 6:
			var foot:=high+Vector3(i*0.48-1.22,0,-1.14)
			solid(foot,Vector3(0.45,0.31+i*0.24,1.21),STONE[i])
			solid(foot+Vector3.DOWN*(0.16+i*0.12),Vector3(0.48,0.045,1.35),GOLD)
	elif zone==4:
		for s in [-1,1]:
			var q:=high+Vector3(s*1.35,-0.31,0)
			cylinder(self,q,0.16,0.16,5.0,0x854b33).rotation.x=PI/2
			for i in 5:
				cylinder(self,q+Vector3(0,0,i-2),0.212,0.212,0.14,GOLD).rotation.x=PI/2
		if mark in ["J","U"]:
			prop_model("prop_blue_anvil",self,p+Vector3(1.55,0,-1.45),1.05,-0.4)
			glow_at(p+Vector3(1.55,1.25,-1.45),0x6ecbff,1.4,3.6)
	elif zone==5:
		for s in [-1,1]:
			pipe_organ(p+Vector3(1.17*s,2.48,-1.52),1.62)
	if mark in ["B","K","S"]:
		for s in [-1,1]:
			solid(p+Vector3(s*0.89,0.009,0),Vector3(0.033,0.012,4.99),GOLD)
			for j in 7:
				solid(p+Vector3(s*0.962,0.009,j*0.64-1.92),Vector3(0.085,0.012,0.085),GOLD,PI/4)
		solid(p+Vector3.UP*0.004,Vector3(1.74,0.009,4.98),[0,0x64252b,0x144446,0x482948,0x49221d,0x284673][zone])

func play_pose(actor:Node3D,prefix:String):
	if not actor.has_meta("player"):return
	var player:AnimationPlayer=actor.get_meta("player")
	for clip in player.get_animation_list():
		if clip.begins_with(prefix) or (prefix in ["09_","18_","01_","Idle"] and ("Idle" in clip or clip.begins_with("01_"))):
			player.get_animation(clip).loop_mode=Animation.LOOP_LINEAR
			player.play(clip)
			player.advance(0.15)
			break

func town_tree(p:Vector3,facts:Dictionary):
	var count:=int(facts.extra.saved)
	for i in 20:
		var a:=TAU*i/20.0
		var q:=p+Vector3(1.89*cos(a),3.22,1.89*sin(a))
		cylinder(self,q,0.014,0.014,1.27,0x835e43)
		cylinder(self,q+Vector3.DOWN*0.69,0.108,0.064,0.21,0xffca68 if i<facts.bells else 0x563c32,i<facts.bells)
	for i in count:
		var a:=TAU*i/20.0
		var q:=p+Vector3(1.37*cos(a),0.037,1.37*sin(a))
		cylinder(self,q,0.084,0.076,0.068,0x47afba,true)
	if facts.journey.choices[1]==1:
		var kid:=model("pip",p+Vector3(1.35,0,-1.46))
		play_pose(kid,"09_")
		kid.scale=Vector3.ONE*0.84
		kid.look_at(p,Vector3.UP,true)
		people["pip"]=kid

func story_place(p:Vector3,mark:String,d:int,facts:Dictionary):
	if mark=="Z":
		for i in 6:
			solid(p+Vector3(0,0.013,i*0.64-1.61),Vector3(4.3,0.024,0.61),0x102745)
			for s in [-1,1]:
				cylinder(self,p+Vector3(s*1.66,0.51,i*0.64-1.61),0.186,0.005,0.68+i*0.12,ICE,true)
		glow_at(p+Vector3.UP*0.7,ICE,3,3)
		return
	if mark=="N":
		lamp(p+Vector3(1.2,0,-0.92))
		pipe_organ(p+Vector3(1.1,0,-1.8))
		return
	if mark=="Q":
		var post:=anchor(p+Vector3(0.52,0,-1.41))
		post.rotation.y=-0.75
		if not prop_model("prop_notice_board",post,Vector3.ZERO,1.88,0.0):
			box(post,Vector3.UP*0.86,Vector3(0.105,1.72,0.105),0x845233)
			box(post,Vector3.UP*1.48,Vector3(1,0.8,0.096),0x553522)
			box(post,Vector3(0,1.49,0.061),Vector3(0.71,0.68,0.022),0xf2d79e)
			for i in 6:
				box(post,Vector3(0,1.29+i*0.078,0.081),Vector3(0.34+0.16*sin(i),0.016,0.008),0x542e1c)
			cylinder(post,Vector3(0,1.77,0.104),0.076,0.076,0.04,0xb22523).rotation.x=PI/2
		glow_at(post.position+Vector3.UP*2,0xffca81,1.2,3.3)
		return
	witness=p+Vector3(0,0,-1.52)
	var base:=witness+Vector3(-0.83,0,0)
	beacon=anchor(base+Vector3.UP*1.7)
	cylinder(self,base+Vector3.UP*0.66,0.29,0.162,1.32,0x574233)
	cylinder(beacon,Vector3.ZERO,0.142,0.14,0.38,0xc8f7ff,true)
	for s in [-1,1]:
		cylinder(beacon,Vector3.UP*s*0.21,0.235,0.155,0.082,GOLD)
	glow_at(base+Vector3.UP*1.71,0xc7f3ff,2.4,4.8)
	if d==1 and facts.extra.resolved==0:
		lost_boy=model("pip",witness+Vector3.UP*0.34)
		play_pose(lost_boy,"18_")
		lost_boy.scale=Vector3.ONE*0.86
		cylinder(self,witness+Vector3.UP*0.028,0.69,0.69,0.042,0x090f19)
		cylinder(self,witness+Vector3.UP*0.31,0.46,0.46,0.069,0x69412c)
		for side in [-1,1]:
			cylinder(self,witness+Vector3(side*0.41,2.18,-0.08),0.018,0.019,3.75,0xb4894a)
	else:
		pipe_organ(witness)
	var coffer:=anchor(witness+Vector3(0.89,0.25,0.05))
	box(coffer,Vector3.ZERO,Vector3(0.72,0.46,0.38),0x67371e)
	for s in [-1,1]:
		box(coffer,Vector3(s*0.24,0,0),Vector3(0.065,0.5,0.412),GOLD)
