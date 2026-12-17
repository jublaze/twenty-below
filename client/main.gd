extends Node3D

const World = preload("res://world.gd")
const DIR = [Vector3.FORWARD, Vector3.RIGHT, Vector3.BACK, Vector3.LEFT]
const INK = Color("09141fee")
const GOLD = Color("eac381")
const PALE = Color("f1ecdf")
const COOL = Color("a7d8e8")
var world := World.new()
var camera := Camera3D.new()
var ui := CanvasLayer.new()
var story: Label
var actions: HBoxContainer
var step_light := OmniLight3D.new()
var hero: Node3D
var active_model := -1
var overlay := ""
var saves: Array = []
var slot := 1
var selection := 0
var choice := 0
var role_wizard := false
var abilities:=[2,2,1,0,1,0]
var birth_feat:=0
var birth_skill:=0
var paintings:ImageTexture
const ATTRS=["Strength","Dexterity","Constitution","Intelligence","Wisdom","Charisma"]
const START_FEATS=["Dodge Focus  •  +1 defense","Wealthy  •  +4 Wealth","Great Fortitude  •  +2 Fortitude","Iron Will  •  +2 Will","Lightning Reflexes  •  +2 Reflex"]
const START_SKILLS=["Survival  •  cold","Search  •  traps","Sense Motive  •  ambushes"]

func preset():
	abilities=[0,1,1,2,2,0] if role_wizard else [2,2,1,0,1,0]

func points_left()->int:
	return 6-abilities.reduce(func(acc,v):return acc+v,0)

func origins():
	var build:=exchange("preview %s %s"%["wizard" if role_wizard else "fighter",",".join(abilities+[birth_feat,birth_skill])])
	if not build.has("sheet"):return
	var stats:Dictionary=build.sheet
	var role:="Wizard" if role_wizard else "Fighter"
	var line:="Attack +%d     Defense %d     Toughness +%d     Fort +%d     Reflex +%d     Will +%d"%[build.attack,build.defense,build.tough,stats.fort,stats.reflex,stats.will]
	var money:="Wealth %d     •     %.2f%% each midnight     •     %d trained skills"%[stats.wealth,stats.rate/100.0,stats.skills.size()]
	if overlay=="Origins":
		sheet("II     Spend thy six points     /     %d left"%points_left(),line+"\n"+money,false,224)
		grid.position.x+=524
		grid.size.x-=524
		grid.add_theme_constant_override("v_separation",4)
		var use_for:=["Weapon damage","Aim, defense and Reflex","Toughness and Fortitude","Skills and spell aim","Will and fire damage","Wealth and interest"]
		for j in 6:
			var y:=233+49*j
			label(ATTRS[j],Vector2(menu_x,y),138,19,PALE)
			label("+%d"%abilities[j],Vector2(menu_x+140,y-2),48,21,GOLD)
			label(use_for[j],Vector2(menu_x+194,y),307,18,PALE)
			option("−","take"+str(j))
			option("+","add"+str(j))
		label("Each score can reach +5. Take a point back with −.",Vector2(menu_x,534),514,17,GOLD)
		label("Or try the "+role+" spread and change it to thy liking.",Vector2(menu_x,574),517,17,PALE)
		option("Reset","zero")
		option(role+" spread","preset")
		option("Back","backui")
		option("Next   ›" if points_left()==0 else "%d left"%points_left(),"done",points_left()==0)
		key_buttons[-1].disabled=points_left()!=0
	elif overlay=="Gifts":
		sheet("III     One human feat and one skill",line+"\n"+money,false,256)
		label("B O N U S    F E A T",Vector2(menu_x,214),390,16,GOLD)
		label("T R A I N I N G",Vector2(menu_x+434,214),390,16,GOLD)
		for j in 5:
			option(("✓   " if j==birth_feat else "")+START_FEATS[j],"gift"+str(j),j==birth_feat)
			if j<3:option(("✓   " if j==birth_skill else "")+START_SKILLS[j],"study"+str(j),j==birth_skill)
			elif j==3:option("Back to abilities","backui")
			else:option("Review thy hero   ›","review",true)
		label("Thy path grants     "+"   •   ".join(stats.role_feats),Vector2(menu_x,551),menu_width,17,GOLD)
	else:
		sheet("IV     "+(nickname.strip_edges() if nickname.strip_edges() else "Adventurer")+"     /     Human "+role,line+"\n"+money,false,533)
		for j in 6:
			label(ATTRS[j]+"   +"+str(abilities[j]),Vector2(menu_x+284*(j%3),237+46*floori(j/3.0)),278,22,GOLD)
		label(START_FEATS[birth_feat]+"      /      "+START_SKILLS[birth_skill],Vector2(menu_x,346),menu_width,20,PALE)
		label("   •   ".join(stats.role_feats),Vector2(menu_x,398),menu_width,18,PALE)
		label("Clothes, twelve silver and "+("an ash staff." if role_wizard else "a short sword."),Vector2(menu_x,452),menu_width,20,GOLD)
		option("Back to gifts","backui")
		option("Replace save?" if saves[slot-1] else "Enter Hearthcross","begin",true)

func town_portrait():
	if state.is_empty():return
	var idx:=-1
	if overlay=="Pip" or (state.menu=="Lamp" and state.depth==1):idx=6
	elif state.menu=="Return":idx=7
	elif state.depth==0 and (state.menu in ["Inn","Shop","Bank","Shrine","Lift"] or overlay in ["Crier","Rumor","Gossip"]):
		idx="IHPAS.".find(state.tile)
	if idx<0:return
	if not paintings:
		var canvas:=Image.load_from_file(ProjectSettings.globalize_path("res://people.png"))
		if canvas==null or canvas.is_empty():return
		paintings=ImageTexture.create_from_image(canvas)
	var region:=AtlasTexture.new()
	region.atlas=paintings
	var cell:=paintings.get_size()/Vector2(4,2)
	region.region=Rect2(Vector2(idx%4,floori(idx/4.0))*cell+Vector2.ONE*3,cell-Vector2.ONE*6)
	art("frame",32,65,570,590,GOLD,0)
	var canvas_rect:=TextureRect.new()
	canvas_rect.texture=region
	canvas_rect.position=Vector2(50,85)
	canvas_rect.size=Vector2(534,534)
	canvas_rect.expand_mode=TextureRect.EXPAND_IGNORE_SIZE
	canvas_rect.mouse_filter=Control.MOUSE_FILTER_IGNORE
	ui.add_child(canvas_rect)
	art("rail",60,620,514,20)

var nickname := "Ash"
var calendar := PackedStringArray()
var sky := WorldEnvironment.new()
var page := 0
const PEOPLE = ["fighter","wizard","alyssa","orinda","regis"]
var enemy: Node3D
var state: Dictionary = {}
var process_info: Dictionary
var pipe: FileAccess
var busy := false
var quick := false
var testing := false
var capturing := false
var phase_angle := 0.0
var focus := Vector3.ZERO
var facing := Vector3.FORWARD
var closing := false
var echo := AudioStreamPlayer.new()
var ensemble:=preload("res://music.gd").new()
var hand_skeleton: Skeleton3D
var hand_index := -1
var weapon: Node3D
var ambience:=AudioStreamPlayer.new()
var beds:={}
var quiet:=false
var peal := AudioStreamPlayer.new()
var args := OS.get_cmdline_user_args()

func _ready():
	testing = args.has("--smoke") or args.has("--campaign")
	capturing = args.has("--capture")
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color("101b2b")
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color("a5bedf")
	env.ambient_light_energy = 0.49
	env.fog_enabled = true
	env.fog_density = 0.031
	env.fog_light_color = Color("223445")
	env.fog_light_energy = 0.44
	sky.environment = env
	add_child(sky)
	add_child(world)
	add_child(camera)
	camera.current = true
	camera.near = 0.035
	camera.add_child(step_light)
	step_light.omni_range = 6.0
	step_light.light_color = Color("b4ddff")
	step_light.light_energy = 1.7
	add_child(ui)
	load_prefs()
	layout()
	get_tree().auto_accept_quit = false
	if DisplayServer.get_name()!="headless":get_viewport().msaa_3d=Viewport.MSAA_4X
	add_child(ensemble)
	ensemble.configure(not testing)
	add_child(ambience)
	ambience.bus="Effects"
	peal.bus="Effects"
	echo.bus="Effects"
	quiet=FileAccess.file_exists("user://quiet")
	AudioServer.set_bus_mute(0,quiet)
	add_child(echo)
	add_child(peal)
	peal.stream = bell_sound()
	peal.volume_db = -12
	var root := ProjectSettings.globalize_path("res://../")
	var exe := root.path_join("engine/target/debug/below.exe")
	if FileAccess.file_exists(root.path_join("below.exe")):
		exe = root.path_join("below.exe")
	if not FileAccess.file_exists(exe):
		fail("Engine missing. Please run Play.cmd.")
		return
	var cal := root.path_join(".private/calendar.txt")
	if FileAccess.file_exists(cal):
		calendar = FileAccess.get_file_as_string(cal).strip_edges().replace("\r","").split("\n")
	var folder := ProjectSettings.globalize_path("user://heroes")
	if testing or capturing:
		folder = ProjectSettings.globalize_path("user://test-"+str(OS.get_process_id())+"-"+str(Time.get_ticks_usec()))
	process_info = OS.execute_with_pipe(exe,[folder,"--trial"] if testing or capturing else [folder])
	if process_info.is_empty():
		fail("Could not start the engine.")
		return
	pipe = process_info.stdio
	quick = FileAccess.file_exists("user://instant")
	open_roster()
	if args.has("--campaign"):
		await campaign()
	elif testing or capturing:
		await exercise()

# A single bell. The same struck note runs backwards at the fold.
func bell_sound() -> AudioStreamWAV:
	var stream := AudioStreamWAV.new()
	stream.mix_rate = 22050
	stream.format = AudioStreamWAV.FORMAT_16_BITS
	var data := PackedByteArray()
	data.resize(2 * stream.mix_rate * 2)
	for i in 2 * stream.mix_rate:
		var t := float(i) / stream.mix_rate
		var w := TAU * 394.0 * t
		var note := 0.53*sin(w)+0.26*sin(2.01*w)+0.14*sin(2.72*w)+0.07*sin(4.16*w)
		var envelope := minf(t*200,1.0)*exp(-2.8*t)*minf(1.0,(2.0-t)*20)
		data.encode_s16(i*2,int(32000.0*envelope*note))
	stream.data = data
	return stream

func ring(speed: float, reverse := false):
	if testing:return
	var sound := peal.stream as AudioStreamWAV
	var data := sound.data
	if reverse:
		for i in data.size()/4:
			var a := i*2
			var b := data.size()-2-a
			var sample := data.decode_s16(a)
			data.encode_s16(a,data.decode_s16(b))
			data.encode_s16(b,sample)
		sound = sound.duplicate()
		sound.data = data
		echo.stream = sound
		echo.volume_db = peal.volume_db
		echo.pitch_scale = speed
		echo.play()
	else:
		peal.pitch_scale = speed
		peal.play()

func _notification(what: int):
	if what==NOTIFICATION_WM_CLOSE_REQUEST:
		shutdown()

func shutdown():
	if closing:
		return
	closing = true
	ambience.stop()
	ambience.stream=null
	beds.clear()
	peal.stop()
	ensemble.stop()
	echo.stop()
	# Let the mixer release active voices before the project is unloaded.
	await get_tree().create_timer(0.42).timeout
	get_tree().quit()

func _exit_tree():
	if pipe and pipe.is_open():
		pipe.store_line("quit")
		pipe.close()
	process_info.clear()

func fail(reason: String):
	story.text = reason
	push_error(reason)
	busy = true
	if testing or capturing:
		get_tree().quit(1)

func exchange(cmd: String) -> Dictionary:
	var intent:=cmd
	if not state.is_empty() and cmd!="slots" and not cmd.begins_with("forge ") and not cmd.begins_with("load "):
		intent="@%d %s"%[state.journey.revision,cmd]
	pipe.store_line(intent)
	var result = JSON.parse_string(pipe.get_line())
	if not result is Dictionary:
		fail("Engine stopped. Relaunch to resume your last save.")
		return {}
	return result

func date_text() -> String:
	var days := int(state.minutes/1440.0)
	var year := 1970
	while true:
		var leap := ((year+1)%4==0 and ((year+1)%100!=0 or (year+1)%400==0))
		var count := 366 if leap else 365
		if days<count:
			break
		days-=count
		year+=1
	var date := "Day %d"%[days+1]
	if calendar.size()>=18:
		date = calendar[days/30]+" "+str(days%30+1) if days<360 else calendar[days-348]
	return "%s   /   Y%d   %02d:%02d"%[date,year-1969,int(state.minutes/60.0)%24,int(state.minutes)%60]

func set_hero(id: int):
	if id==active_model and is_instance_valid(hero):
		return
	if is_instance_valid(hero):
		hero.queue_free()
	active_model=id
	hero=world.model(PEOPLE[id],Vector3.ZERO)
	shade(hero)
	hand_index=-1
	for skeleton in hero.find_children("*","Skeleton3D",true,false):
		for i in skeleton.get_bone_count():
			if String(skeleton.get_bone_name(i)).ends_with("RightHand"):
				hand_skeleton=skeleton
				hand_index=i
	weapon=null
	animate(hero,"01_",true)

var contact:GradientTexture2D
func shade(actor: Node3D):
	if not contact:
		contact=GradientTexture2D.new()
		contact.width=128
		contact.height=128
		contact.fill=GradientTexture2D.FILL_RADIAL
		contact.fill_from=Vector2(.5,.5)
		contact.fill_to=Vector2(1,.5)
		contact.gradient=Gradient.new()
		contact.gradient.offsets=PackedFloat32Array([0,.43,1.0])
		contact.gradient.colors=PackedColorArray([Color("06040adf"),Color("06040a99"),Color("06040a00")])
	var disk:=PlaneMesh.new()
	disk.size=Vector2(1.38,2.05 if actor.get_meta("height",2.0)<1.25 else 1.54)
	var node:=world.part(actor,disk,Vector3.UP*.023,0x0c121b)
	var mat:=StandardMaterial3D.new()
	mat.transparency=BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.albedo_texture=contact
	mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	node.material_override=mat
	node.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF

# Gentle beating partials above a filtered draft. Cache one loop per setting.
func air(town:bool):
	if testing:return
	if not beds.has(town):
		var loop:=AudioStreamWAV.new()
		loop.mix_rate=11025
		loop.format=AudioStreamWAV.FORMAT_16_BITS
		loop.loop_mode=AudioStreamWAV.LOOP_FORWARD
		loop.loop_end=loop.mix_rate*8
		var rng:=RandomNumberGenerator.new()
		rng.seed=9731
		var data:=PackedByteArray()
		data.resize(loop.loop_end*2)
		var wind:=0.0
		for i in loop.loop_end:
			var t:=float(i)/loop.mix_rate
			var beat:=sin(t*TAU*0.125)
			wind=0.958*wind+0.042*rng.randf_range(-1,1)
			var v:=wind*(0.9+0.43*beat)*minf(1.0,minf(t,8.0-t)*6.0)
			if town:
				v+=sin(TAU*147*t)*0.086+sin(TAU*220*t)*0.06
				var pick:=fmod(t,2.0)
				var hz:float=[440.0,587.25,554.375,330.0][int(t/2.0)]
				v+=0.25*sin(TAU*pick*hz)*exp(-3.2*pick)*minf(pick*28,1)
			else:
				v+=sin(TAU*73.5*t)*(0.12+0.051*beat)+sin(TAU*110.25*t)*0.062
				var drop:=fmod(t,4.0)
				v+=0.28*sin(TAU*drop*(665+drop*950))*exp(-17*drop)*minf(drop*200,1)
			data.encode_s16(i*2,int(clampf(v,-1,1)*31000))
		loop.data=data
		beds[town]=loop
	if ambience.stream!=beds[town]:
		ambience.stream=beds[town]
		ambience.volume_db=-29
		ambience.play()

func build_place(rows: Array, depth: int):
	air(depth==0)
	ambience.pitch_scale=1.0-0.008*depth
	var old := world
	remove_child(old)
	old.queue_free()
	world=World.new()
	add_child(world)
	world.make(rows,depth,-1 if state.is_empty() else int(state.get("warden_kind",0)),state)
	active_model=-1
	shoulder_pieces.clear()
	hero=null
	enemy=null
	sky.environment.background_color=Color("483949") if depth==0 else Color("0e1826")
	sky.environment.ambient_light_color=Color("ffdeb4") if depth==0 else Color("a5bedf")
	step_light.light_energy=1.03 if depth==0 else 1.54
	sky.environment.fog_light_color=Color("67404a") if depth==0 else Color("223445")
	step_light.light_color=Color("ffe6be") if depth==0 else Color("b4ddff")

func open_roster():
	var answer := exchange("slots")
	if not answer.has("slots"):
		return
	saves=answer.slots
	state={}
	ensemble.move_to(0,false)
	overlay="Roster"
	page=0
	build_place(["#####","#~~~#","#~~~#","#####"],0)
	preview()

func preview():
	set_hero(choice)
	hero.position=Vector3(10,0,5)
	hero.rotation.y=-0.36
	hero.show()
	camera.position=Vector3(9.08,1.16,7.36)
	camera.look_at(Vector3(9.08,0.94,5))
	camera.fov=54
	sync_ui()


func play_sound(sound: String):
	ensemble.play(sound)

var shoulder_pieces:Dictionary={}
func cap_piece(parent:Node3D,offset:Vector3,radii:Vector3,color:int):
	var dome:=SphereMesh.new()
	dome.radial_segments=20
	dome.rings=10
	var obj:=world.part(parent,dome,offset,color)
	obj.scale=radii*2

func mantle(suit:Node3D,tier:int):
	var tone:Color=[Color.BLACK,Color("7e2730"),Color("205675"),Color("512951"),Color("e8d4a3")][tier]
	var surface:=ImmediateMesh.new()
	var mat:=StandardMaterial3D.new()
	mat.cull_mode=BaseMaterial3D.CULL_DISABLED
	mat.vertex_color_use_as_albedo=true
	var cloth:=MeshInstance3D.new()
	suit.add_child(cloth)
	surface.surface_begin(Mesh.PRIMITIVE_TRIANGLES,mat)
	for panel_id in 20:
		for row in 8:
			for n in [0,1,2,2,1,3]:
				var u:=float(panel_id+n%2)*0.1-1
				var v:=float(row+int(n/2.0))/8.0
				var pleat:=cos(u*PI*4)
				var x:=u*(0.215+0.154*v)
				var y:=1.134-v*(0.811-0.123*u*u+0.027*pleat)
				var z:=-0.217-0.34*pow(v,1.72)+0.158*u*u+0.035*v*pleat
				surface.surface_set_normal(Vector3(0.46*u,0.24,-1).normalized())
				var color:=tone.lightened(0.096*(1-pleat))
				if panel_id in [0,19] or row==7 and tier>=2:color=Color("ae7736")
				surface.surface_set_color(color)
				surface.surface_add_vertex(Vector3(x,y,z))
	surface.surface_end()
	cloth.mesh=surface

func equip():
	if is_instance_valid(weapon):weapon.queue_free()
	weapon=Node3D.new()
	hero.add_child(weapon)
	shoulder_pieces.clear()
	if hero.has_node("Outfit"):
		var old_suit:=hero.get_node("Outfit")
		hero.remove_child(old_suit)
		old_suit.queue_free()
	var suit:=Node3D.new()
	suit.name="Outfit"
	hero.add_child(suit)
	if state.cloak:mantle(suit,int(state.cloak))
	if state.armor:
		var metal:int=[0,0x734427,0x566378,0x76502a,0xadc5db][int(state.armor)]
		for sign in [-1.0,1.0]:
			var pad:=Node3D.new()
			suit.add_child(pad)
			pad.position=Vector3(sign*0.3,1.025,0)
			if hand_index>=0:
				for i in hand_skeleton.get_bone_count():
					if String(hand_skeleton.get_bone_name(i)).ends_with("RightArm" if sign<0 else "LeftArm"):
						shoulder_pieces[i]=pad
			cap_piece(pad,Vector3.ZERO,Vector3(0.134,0.096,0.136),metal)
			var edge:=0xd0a057 if state.armor>=3 else 0x9a7146
			cap_piece(pad,Vector3(0,-0.026,0),Vector3(0.139,0.022,0.14),edge)
			for j in 3:
				cap_piece(pad,Vector3(sign*(0.133-0.023*absi(j-1)),0.003,(j-1)*0.069),Vector3.ONE*0.014,edge)
	if state.hero.shield:
		var disc:=world.cylinder(suit,Vector3(0.34,0.9,0.22),0.28,0.29,0.043,0x4483a4 if state.wizard else 0x72352a)
		disc.rotation.z=PI/2
		var rim:=TorusMesh.new()
		rim.inner_radius=0.26
		rim.outer_radius=0.30
		world.part(suit,rim,disc.position,0xe7b65d,state.wizard).rotation.z=PI/2
	if state.wizard:
		weapon.position=Vector3(-0.32,0.76,0.25)
		weapon.rotation.x=0.54
		world.cylinder(weapon,Vector3.UP*0.07,0.024,0.038,1.53,0x78412a)
		for h in [-0.66,0.14,0.73,0.82]:
			world.cylinder(weapon,Vector3.UP*h,0.044,0.044,0.044,0xd8a349)
		var circlet:=TorusMesh.new()
		circlet.inner_radius=0.107
		circlet.outer_radius=0.124
		world.part(weapon,circlet,Vector3.UP*0.948,0xd6a552).rotation.z=PI/2
		var cut:=PrismMesh.new()
		cut.size=Vector3(.085,.112,.108)
		for side in [1,-1]:
			var jewel:=world.part(weapon,cut,Vector3.UP*(.947+side*.047),0x2499bf if side>0 else 0x17477a,true)
			jewel.rotation=Vector3(0,PI/2,0 if side>0 else PI)
		for j in 8:
			var a:=j*PI/4.0
			cap_piece(weapon,Vector3(0,.948+sin(a)*.119,cos(a)*.119),Vector3.ONE*.018,0xffd384)
		return
	var length:=0.35+float(state.weapon)*0.13
	world.cylinder(weapon,Vector3.ZERO,0.029,0.029,0.22,0x4a2e22)
	world.box(weapon,Vector3.UP*0.10,Vector3(0.048,0.043,0.23),0xb57532)
	world.cylinder(weapon,Vector3.UP*0.025-Vector3.UP*0.16,0.05,0.04,0.062,0xe9c879)
	var blade:=world.cylinder(weapon,Vector3.UP*(0.12+length/2),0.055,0.008,length,0x97d9ec if state.weapon>=3 else 0xb9c8ce,state.weapon>=3)
	blade.scale.x=0.45
	weapon.rotation.x=1.14
	weapon.position=Vector3(-0.32,0.76,0.25)

func _process(_delta: float):
	if not is_instance_valid(weapon) or not hero.visible or hand_index<0:return
	for i in shoulder_pieces:
		var pad:Node3D=shoulder_pieces[i]
		if is_instance_valid(pad):
			pad.global_position=hand_skeleton.to_global(hand_skeleton.get_bone_global_pose(i).origin)+Vector3.DOWN*0.042
	var joint:=hand_skeleton.get_bone_global_pose(hand_index)
	weapon.global_position=hand_skeleton.to_global(joint.origin)+Vector3.DOWN*0.042+facing*0.04

func fire_arc():
	var bolt:=world.anchor(hero.position+Vector3.UP*0.86+facing*0.3)
	for i in 11:
		var ember:=SphereMesh.new()
		ember.radius=.127-i*.009
		ember.height=ember.radius*2
		world.part(bolt,ember,Vector3.UP*sin(i*2.0)*.05-facing*i*.043,0xff9523 if i<3 else 0xec3812,true)
	var path:=create_tween()
	path.tween_property(bolt,"position",enemy.position+Vector3.UP*0.82,0.21)
	path.parallel().tween_property(bolt,"rotation:y",0.28,0.21)
	path.tween_property(bolt,"scale",Vector3.ZERO,0.10)
	path.tween_callback(bolt.queue_free)

func panel(pos: Vector2, size: Vector2, tint: Color):
	var bg := ColorRect.new()
	bg.position = pos
	bg.size = size
	bg.color = tint
	bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bg.z_index=1 if size.x<=30 else 0
	ui.add_child(bg)

func label(value: String, pos: Vector2, w: int, px: int, tint: Color, align := HORIZONTAL_ALIGNMENT_LEFT) -> Label:
	var l := Label.new()
	l.position = pos
	l.size = Vector2(w,36)
	l.text = value
	if px>=19:l.add_theme_font_override("font",serif)
	l.add_theme_font_size_override("font_size",px+2 if large and px>=15 and px<=22 else px)
	l.add_theme_color_override("font_color",tint)
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	l.horizontal_alignment = align
	l.z_index=3
	l.mouse_filter=Control.MOUSE_FILTER_IGNORE
	ui.add_child(l)
	return l

var keys := []
var key_buttons := []
var grid: GridContainer
var edit: LineEdit
var menu_x := 0
var menu_width := 0

func layout():
	serif.font_names=PackedStringArray(["Georgia","Palatino Linotype","Cambria","Times New Roman"])
	story=label("",Vector2(40,560),1200,20,PALE,HORIZONTAL_ALIGNMENT_CENTER)

func control(title: String,cmd: String,parent: Control,special := false):
	var b := Button.new()
	b.text = title
	b.add_theme_font_override("font",serif)
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(122,45)
	if state.get("menu")=="Shop":b.clip_text=true
	b.add_theme_font_size_override("font_size",18 if large else 17)
	b.add_theme_color_override("font_color",GOLD if special else PALE)
	for mode in ["normal","hover","pressed"]:
		var style := StyleBoxFlat.new()
		style.bg_color = Color("25343a") if mode=="normal" else Color("614a37")
		style.border_color = GOLD if special else Color("806847")
		style.set_border_width_all(1)
		style.set_corner_radius_all(10)
		style.shadow_size=3
		style.shadow_color=Color(0,0,0,.33)
		style.content_margin_left = 10
		style.content_margin_right = 10
		b.add_theme_stylebox_override(mode,style)
	b.pressed.connect(command.bind(cmd))
	b.size_flags_horizontal=Control.SIZE_EXPAND_FILL
	parent.add_child(b)
	keys.append(cmd)
	key_buttons.append(b)

func option(title: String,cmd: String,special := false):
	var n := keys.size()+1
	control((str(n)+"    " if n<10 and overlay!="Origins" else "")+title,cmd,grid,special)

func sheet(title: String, detail: String, side := false, y := 215, columns := 2):
	menu_x=(32 if state.is_empty() else 626) if side else 179
	menu_width=622 if side else 922
	art("paper" if overlay=="Map" else "frame",menu_x,32,menu_width,656,GOLD,0)
	var ink:=Color("432c20") if overlay=="Map" else PALE
	var accent:=Color("593a27") if overlay=="Map" else GOLD
	menu_x+=32
	menu_width-=64
	label(HOST[state.tile] if not state.is_empty() and state.depth==0 and state.menu in ["Inn","Shop","Shrine","Bank","Lift"] else "T W E N T Y    B E L O W",Vector2(menu_x,53),menu_width,16,accent)
	art("rail",menu_x,84,menu_width,16)
	label(title,Vector2(menu_x,101),menu_width,32,ink)
	var note:=label(detail,Vector2(menu_x,156),menu_width,18,ink)
	note.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	grid=GridContainer.new()
	grid.position=Vector2(menu_x,y)
	grid.size=Vector2(menu_width,0)
	grid.columns=columns
	grid.add_theme_constant_override("h_separation",10)
	grid.add_theme_constant_override("v_separation",9)
	grid.z_index=4
	ui.add_child(grid)
	label("By My Beard and Battlements     •     1.2" if overlay=="Roster" else ("A   Choose     B   Back" if input_style=="controller" else "Enter   Choose      Esc   Back"),Vector2(menu_x,628),menu_width,15,accent)

func sync_ui():
	set_view()
	for child in ui.get_children():
		ui.remove_child(child)
		child.queue_free()
	keys.clear()
	key_buttons.clear()
	selection=0
	edit=null
	if (not state.is_empty() and state.menu!="" and state.menu!="Lamp" or overlay in ["Pip","Gossip","Rumor","Crier","Origins","Gifts","Review","Sheet","Skills","Kit"]):
		panel(Vector2.ZERO,Vector2(1280,720),Color("07121cd9"))
	story=label("",Vector2(40,565),1200,21,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	if overlay in ["Origins","Gifts","Review"]:
		origins()
	elif overlay=="Skills":
		skill_page()
	elif overlay=="Kit":
		kit_page()
	elif overlay=="Keys":
		draw_bindings()
	elif overlay=="Ledger":
		ledger()
	elif overlay=="Pip":
		small_scene("Pip, still employed","Thou didst save my neck. I would bow, but I am giving it the day off.")
		option("Wise indeed","backui")
	elif overlay=="Spring":
		spring_choice()
	elif overlay=="Gossip":
		gossip()
	elif overlay=="Crier":
		crier()
	elif overlay=="Rumor":
		small_scene("Hal, town crier","South to the well. Down to the rope. Right to the beast.\n\nIf ye meet my hat, tell it I miss it.")
		option("Fare thee well","backui")
	elif overlay=="Roster":
		sheet("Twenty Below","Twenty bells fell down the well.\nOne hero. A very long rope. What could go wrong?",true,254,1)
		for i in 3:
			option(saves[i] if saves[i] else "New adventurer   /   Slot "+str(i+1),"slot"+str(i),saves[i]!="")
		option("Controls and settings","help")
		option("Flee to Windows","quit")
	elif overlay=="Replace":
		sheet("Character "+str(slot),saves[slot-1],true,233,1)
		if saves[slot-1]!="Unreadable save":
			option("Continue","load "+str(slot),true)
		option("Create a replacement","create")
		option("Back","roster")
	elif overlay=="Create":
		sheet("I     Choose thy path","Human   •   Clothes, twelve silver and "+("an ash staff." if role_wizard else "a short sword.")+"\nNext, spend thy ability points.",true,318)
		edit=LineEdit.new()
		edit.max_length=16
		edit.placeholder_text="Adventurer name"
		edit.position=Vector2(menu_x,236)
		edit.size=Vector2(menu_width,51)
		edit.add_theme_font_size_override("font_size",21)
		edit.text=nickname
		edit.text_changed.connect(func(s): nickname=s)
		edit.text_submitted.connect(func(_s): edit.release_focus())
		edit.z_index=4
		ui.add_child(edit)
		option("Fighter","fighter",not role_wizard)
		option("Wizard","wizard",role_wizard)
		option("Previous look","prevlook")
		option("Next look","nextlook")
		option("Back","roster")
		option("Assign abilities   ›","origins",true)
		label("Wizard   /   Fire Shaping and Lantern Light" if role_wizard else "Fighter   /   Drive and Brace",Vector2(menu_x,548),menu_width,19,GOLD)
	elif overlay=="Confirm":
		sheet("Replace this adventurer?",saves[slot-1]+"\nThe old journey will be lost.",true,263)
		option("Keep save","roster")
		option("Replace permanently","start")
	elif overlay=="Mixer":
		sheet("The minstrels’ gallery","Music    %d%%      /      Effects    %d%%\n\n%s"%[ensemble.music_volume,ensemble.effects_volume,"The hall is muted." if quiet else "Test thy mix with a handful of silver."],false,302)
		option("Music  −","less_music")
		option("Music  +","more_music")
		option("Effects  −","less_fx")
		option("Effects  +","more_fx")
		option("Unmute all" if quiet else "Mute all","audio")
		option("Test coins","hear")
		option("Back","backui")
	elif overlay=="Help":
		sheet("Ye Olde Field Guide","Move   W A S D, arrows or 8 4 2 6.    Use   E, Enter, 5.    Map   Tab.\nClick the sides to turn, high to step, low to back up. Click a place to use it.\n\nFight   1–5.    Flee   3 or 7.    Hero   I.    Bandage   H.    Motion   M.\nD-pad to move. A picks. B goes back. X maps. Y shows thy hero.\n\nF uses thy talent. Look with L. Wait with V. Read thy notes with J.\nFell the warden, take the bell and return to the shrine.\nThy deeds are saved as thou goest.",false,467)
		option("Use smooth motion" if quick else "Use instant motion","motion")
		option("Music & sound","mixer")
		option("Standard print" if large else "Larger print","scale")
		option("Hide sound cues" if subtitles else "Show sound cues","captions")
		option("Extra key bindings","keys")
		option("Back","backui",true)
	elif overlay=="Pause":
		sheet("By the light of the well","Slot %d    /    %s    /    %s"%[slot,state.name,date_text()])
		option("Resume","backui",true)
		option("Controls and settings","help")
		option("Character selection","roster")
		option("Quit to Windows","quit")
	elif overlay=="Depths":
		depths()
	elif overlay=="Map":
		draw_map()
	elif overlay=="Sheet":
		draw_sheet()
	elif overlay=="Log":
		sheet("Rolls and discoveries","\n".join(state.log.slice(-5)),false,558)
		option("Back","journal")
	elif state.menu!="":
		service()
	else:
		hud()
	town_portrait()
	if overlay=="Create" and role_wizard:selection=1
	if keys.size()>0 and (overlay!="" or state.get("menu","")!="" or state.get("phase")=="Duel"):
		highlight()
	if state.get("save_failed",false):
		panel(Vector2(0,0),Vector2(1280,43),Color("801e27"))
		label(state.msg,Vector2(15,2),1250,17,PALE)

func highlight():
	for i in key_buttons.size():
		key_buttons[i].self_modulate=Color(1.55,1.48,1.27) if i==selection else Color.WHITE

const LIGHT:=Color("fff0ce")
const Art=preload("res://engraving.gd")
var serif:=SystemFont.new()
var portrait:SubViewport
var face_id:=-1
var hover_button:Control
var view_locked:=false
var bulletin:=""
var title_back:=false
var roll_text:=""
var pulse:Tween
var input_style:="arrows"
const HOST={"I":"Hugh • Innkeeper","A":"Winnie • Banker","P":"Garrick • Smith","H":"Elin • Bell keeper","S":"Ruth • Lift keeper",".":"Hal • Town crier"}
const SAINT=["Urgency","Joy","Fear","Anger","Sadness","Serenity","Apprehension","Annoyance","Pensiveness","Ecstasy","Terror","Rage","Grief","Dreamer"]
const VERB={"Q":"Read the notice","W":"White lantern","N":"Take shelter","I":"Rest","H":"Pray","A":"Bank","P":"Trade","S":"Take the lift","L":"Pull the chain","F":"Visit the spring","V":"Open the chest","O":"Claim keepsake","R":"Gaze","D":"Solve the riddle","U":"Tend the fire","B":"Take the bell"}

func art(key:String,x:float,y:float,w:float,h:float,color:=GOLD,z:=2):
	var chip:=Art.new()
	chip.mouse_filter=Control.MOUSE_FILTER_IGNORE
	chip.motif=key
	chip.position=Vector2(x,y)
	chip.size=Vector2(w,h)
	chip.hue=color
	chip.font=serif
	chip.z_index=z
	ui.add_child(chip)
	return chip

func face():
	if testing:return null
	if face_id==active_model and portrait:return portrait.get_texture()
	if portrait:portrait.queue_free()
	face_id=active_model
	portrait=SubViewport.new()
	portrait.size=Vector2i(208,208)
	portrait.own_world_3d=true
	portrait.render_target_update_mode=SubViewport.UPDATE_ONCE
	add_child(portrait)
	var scene:=World.new()
	portrait.add_child(scene)
	var model:=scene.model(PEOPLE[active_model],Vector3.ZERO)
	model.rotation.y=-0.22
	var eye:=Camera3D.new()
	scene.add_child(eye)
	eye.position=Vector3(0,1.47,1.74)
	eye.fov=34
	eye.current=true
	var sun:=DirectionalLight3D.new()
	sun.rotation=Vector3(-0.36,-0.52,0)
	sun.light_energy=1.45
	scene.add_child(sun)
	var sky_bg:=Environment.new()
	sky_bg.background_mode=Environment.BG_COLOR
	sky_bg.background_color=Color("31434a")
	sky_bg.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
	sky_bg.ambient_light_color=Color("d4e2fe")
	sky_bg.ambient_light_energy=0.7
	eye.environment=sky_bg
	return portrait.get_texture()

func tag_label(value:String,p:Vector2,w:int,px:int,color:Color,center:=false)->Label:
	var l:=label(value,p,w,px,color,HORIZONTAL_ALIGNMENT_CENTER if center else HORIZONTAL_ALIGNMENT_LEFT)
	l.add_theme_constant_override("outline_size",4)
	l.add_theme_color_override("font_outline_color",Color("0b1019ee"))
	return l

func touch(pos:Vector2,dims:Vector2,cmd:String,hint:String,subtle:=false)->Button:
	var b:=Button.new()
	b.position=pos
	b.size=dims
	b.focus_mode=Control.FOCUS_NONE
	b.flat=true
	b.mouse_default_cursor_shape=Control.CURSOR_POINTING_HAND
	b.tooltip_text=hint
	for mode in ["normal","hover","pressed"]:
		var style:=StyleBoxFlat.new()
		style.set_corner_radius_all(7)
		style.bg_color=Color("00000000") if subtle or mode=="normal" else Color("c1964b50")
		b.add_theme_stylebox_override(mode,style)
	b.pressed.connect(command.bind(cmd))
	b.z_index=6
	ui.add_child(b)
	return b

func aim(x:int,y:int,w:int,h:int,cmd:String,px:float,py:float):
	var b:=touch(Vector2(x,y),Vector2(w,h),cmd,"",true)
	var mark=art(cmd,px,py,44,44,LIGHT,5)
	mark.hide()
	b.mouse_entered.connect(mark.show)
	b.mouse_exited.connect(mark.hide)

var leaf:=0
var rebinding:=""
var bindings:Dictionary={}
var large:=false
var subtitles:=true
var prefs:=ConfigFile.new()
const CUSTOM={"forward":"Forward","back":"Back up","left":"Turn left","right":"Turn right","use":"Use","map":"Map","journal":"Hero","wait":"Wait","inspect":"Inspect","talent":"Talent"}
func load_prefs():
	if testing or capturing:return
	prefs.load("user://settings.cfg")
	ensemble.music_volume=clampi(prefs.get_value("sound","score",65),0,100)
	ensemble.effects_volume=clampi(prefs.get_value("sound","fx",85),0,100)
	bindings=prefs.get_value("controls","keys",{})
	large=prefs.get_value("display","large",false)
	subtitles=prefs.get_value("display","subtitles",true)

func write_prefs():
	if testing or capturing:return
	prefs.set_value("sound","score",ensemble.music_volume)
	prefs.set_value("sound","fx",ensemble.effects_volume)
	prefs.set_value("controls","keys",bindings)
	prefs.set_value("display","large",large)
	prefs.set_value("display","subtitles",subtitles)
	prefs.save("user://settings.cfg")

func draw_bindings():
	sheet("Ye Olde Keys","Choose an action, then press a spare letter. Esc cancels. The original keys still work." if rebinding=="" else "Press a key for "+CUSTOM[rebinding]+". Esc cancels.",false,232)
	for key in CUSTOM:
		var bound:int=bindings.find_key(key) if key in bindings.values() else 0
		option(CUSTOM[key]+"     "+(OS.get_keycode_string(bound) if bound else "—"),"bind "+key)
	option("Clear extra keys","reset_keys")
	option("Back","backui")

func set_view():
	if view_locked and not state.is_empty() and not state.get("foe"):
		camera.position=focus+Vector3.UP*1.55
		camera.rotation=Vector3(0,-float(state.heading)*PI/2,0)
		camera.fov=70
	view_locked=false
	if state.is_empty() or state.foe:return
	if state.menu=="Lamp" and state.depth!=1:
		camera.position=focus+Vector3(0,1.48,0.96)
		camera.look_at(world.witness+Vector3(1.05,1.13,0))
		camera.fov=55
		view_locked=true
	elif overlay=="Spring":
		camera.position=focus+Vector3.UP*1.63-world.WALL_DIR[world.fountain_wall]*0.79
		camera.look_at(world.feature+Vector3.UP*1.23+world.WALL_DIR[world.fountain_wall].cross(Vector3.UP)*1.46)
		camera.fov=59
		view_locked=true

func hud():
	var mist=art("mist",0,0,1280,720,GOLD,0)
	mist.amount=state.heat/100.0
	var profile=art("portrait",20,15,88,88,Color("55cdb2") if state.condition=="Sound" else Color("ff9b66"))
	profile.figure=face()
	profile.amount=clampf(1.0-state.fatigue*0.18,0.16,1)
	tag_label(state.name,Vector2(119,14),225,23,LIGHT)
	tag_label("Lv %d    %s"%[state.level,"Hale" if state.condition=="Sound" else state.condition],Vector2(119,44),240,16,COOL)
	var place:String=state.title if state.depth==0 else "%02d    %s"%[state.depth,state.title]
	if not state.foe:
		var compass=art("compass",490,8,300,63)
		compass.caption="?" if state.journey.lost else ["N","E","S","W"][int(state.heading)]
		tag_label(place,Vector2(390,65),500,19,LIGHT,true)
		var context:String=VERB.get(state.tile,"")
		if state.tile=="." and state.depth==0:context="Hear ye!"
		if state.tile=="S" and state.depth>0:context="Use the stair"
		if state.tile=="O" and state.hero.finds[int(state.depth)]:context=""
		if state.tile=="B" and state.bells>=state.depth or state.tile=="F" and state.floor.drank or state.tile=="V" and state.floor.cache or state.tile=="D" and state.floor.riddle:context=""
		aim(0,108,315,484,"left",48,329)
		aim(965,108,315,484,"right",1188,329)
		aim(315,106,650,168,"forward",618,178)
		aim(315,274,650,198,"use" if context else "forward",618,351)
		aim(315,472,650,130,"back",618,492)
		if context:
			art("frame",506,630,268,61)
			var hint:String={"pad":"5","controller":"A","mouse":"◆"}.get(input_style,"E")
			tag_label(hint+"     "+context,Vector2(509,642),262,20,LIGHT,true)
			touch(Vector2(506,630),Vector2(268,61),"use","Interact")
		if state.depth>0:
			if state.journey.omen or state.journey.guard:
				tag_label("Lantern lit" if state.journey.omen else "Braced",Vector2(26,103),210,17,GOLD)
			var chill:String="%d°F   •   "%state.extra.temp+("Safe" if state.extra.next==0 else "Cold check in %d min"%state.extra.next)
			tag_label(chill,Vector2(952,611),299,16,COOL,true)
		if bulletin:
			var plaque:=tag_label(bulletin,Vector2(148,561),984,21,LIGHT,true)
			plaque.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
			var fade:=plaque.create_tween()
			fade.tween_interval(3.4)
			fade.tween_property(plaque,"modulate:a",0.0,0.55)
		for i in 4:
			var item:String=["heat","food","water","silver"][i]
			var x:=24+i*86
			art(item,x,663,28,28,Color("ee8254") if i==0 else GOLD)
			tag_label(str(int(state[item])),Vector2(x+33,658),58,18,Color("ff9464") if (i==0 and state.heat<=20) or (i in [1,2] and state[item]==0) else LIGHT)
		touch(Vector2(15,646),Vector2(338,58),"journal","Warmth, rations, water, silver")
	else:
		duel_hud()
	if not state.foe:
		touch(Vector2(13,9),Vector2(264,87),"journal","Hero and rolls  [I]")
		art("bell",1141,659,30,30)
		tag_label("%d / 20"%state.bells,Vector2(1180,656),98,18,LIGHT)
	for i in 3:
		if i==0 and state.foe:continue
		var x:=1083+i*59
		var cmd:String=["map","journal","pause"][i]
		art(cmd,x+8,25,34,34,LIGHT)
		touch(Vector2(x,15),Vector2(50,54),cmd,["Map  [Tab]","Hero  [I]","Menu  [Esc]"][i])

func duel_hud():
	tag_label("%s    ·    Lv %d"%[state.foe.name,state.foe.level],Vector2(300,16),680,25,LIGHT,true)
	var wounds:Dictionary=state.foe.track
	var line:="Defense %d    •    %d hurt    •    %d wounds"%[state.foe.defense,wounds.hurt,wounds.wounds]
	if int(state.foe.rounds)%3==2:
		line=["Cutpurse","Cutpurse","Crush","Cutpurse","Dread","Regrowth","Crush","Dread","Dread","Crush","Crush","Crush","Dread","Frostfire","Frostfire","Gnaw","Crush","Dread","Web"][int(state.foe.kind)]+"! Guard or rally."
	tag_label(line,Vector2(320,51),640,17,GOLD,true)
	art("rail",490,91,300,20)
	tag_label("Fatigue %d     •     Courage %d     •     Heat %d"%[state.fatigue,state.conviction,state.heat],Vector2(25,98),370,16,LIGHT)
	var quip:String=state.msg
	if state.msg.begins_with("The warden") or state.msg.begins_with("Boots on") or state.msg.begins_with("An outcast"):
		quip=["He hath sharp claws and a fine opinion of himself.","Thy purse has caught his eye.","His knuckles have met many a nose.","His beard is older than thy town.","She knows a song that makes teeth itch.","He grows back. How rude.","He hath mistaken thee for lunch.","Thou lookest oddly familiar.","He sniffs. Thou smellest alive.","Mind the horns. Both of them.","His left boot is a former inn.","Thou art roughly the size of his breakfast.","She begs thee to stay for a bite.","The fire here eats warmth.","Ye olde dragon. Ye tiny hero.","It smelleth thy lunch.","That howl needs no reply.","All bones. No manners.","Eight feet. Not a single boot."][int(state.foe.kind)]
		if state.foe.level==20:quip="The little king bows. At last, a guest."
	if state.msg.begins_with("You ") and state.msg.contains("/"):
		quip=state.msg.get_slice("/",0).strip_edges()
		if state.msg.contains("Stunned"):quip+="    •    Stunned!"
		elif state.msg.contains("Foe hits"):quip+="    •    A hit on thee!"
		elif state.msg.contains("Foe "):quip+="    •    They miss!"
	tag_label(quip,Vector2(40,559),1200,19,LIGHT,true)
	actions=HBoxContainer.new()
	actions.position=Vector2(128,619)
	actions.size=Vector2(1024,68)
	actions.add_theme_constant_override("separation",12)
	ui.add_child(actions)
	for i in 5:
		var cmd:String=["attack","power","retreat","guard","rally"][i]
		var title:String=["Strike","Fire Shaping" if state.wizard else "Drive","Retreat","Guard","Rally"][i]
		control("       "+str(i+1)+"   "+title,cmd,actions,cmd=="power" and state.power)
		art(cmd,145+207*i,637,30,30,Color("ff9b58") if cmd=="power" else GOLD,5)
		key_buttons[-1].tooltip_text=["Strike with thy blade.","Risk fatigue for a stronger blow.","Go back one step. The warden keeps its wounds.","+4 defense, −3 attack. Stop a special move.","Spend one Conviction to mend and block."][i]

func small_scene(title:String,detail:String,side:=true):
	menu_x=708 if side else 312
	menu_width=509 if side else 654
	art("frame",menu_x-27,109,menu_width+54,502)
	label(title,Vector2(menu_x,154),menu_width,30,LIGHT)
	art("rail",menu_x,200,menu_width,22)
	var note:=label(detail,Vector2(menu_x,239),menu_width,21,PALE)
	note.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	grid=GridContainer.new()
	grid.position=Vector2(menu_x,399)
	grid.size=Vector2(menu_width,0)
	grid.columns=1
	grid.add_theme_constant_override("v_separation",10)
	grid.z_index=4
	ui.add_child(grid)

func spring_choice():
	var i:=(int(state.depth)-1)%14
	var sayings:=["The lady is made of stone. The water appears far less so.","She laughs. A silver coin pops out of thy ear.","Thy reflection runs away. Thou art still here.","The water boils. It feels cool to the touch.","A single tear runs uphill.","Even thy boots stop squeaking.","A tiny voice asks if the coast is clear.","Someone has left a wet sock on the altar.","Thy face in the pool is twenty years older.","The water sings. It knows the rude verse.","A hand rises from the pool. It waves politely.","The stone shakes. A small fish looks ashamed.","She holds an empty bell. It rings for thee.","The lady sleeps. Thy reflection is wide awake."]
	small_scene("Saint of "+SAINT[i],"Lo! A fountain!\n"+sayings[i])
	option("Drink thereof","use",true)
	option("Leave well enough alone","backui")

func crier():
	var news:=["First, head south to the well. Then go down. Mind the bit with teeth.","The bank pays thee at midnight. No work required. A fine job indeed!","A warden keeps its wounds if ye run. Alas, so dost thou.","A mirror knows the way. It charges one good look.","A cold hero is a short tale. Find a hearth before thy toes resign.","The king has banned loud bells. We have taken this as a challenge."]
	small_scene("Hal, town crier",state.extra.news if state.journey.last_news else news[(int(state.bells)+int(state.minutes/1440.0))%news.size()])
	option("Tell me of the well","rumor")
	if world.people.has("pip"):option("Speak with Pip","pip")
	option("Good day, Hal","backui",true)

func draw_map():
	sheet(state.title+"    /    %02d"%state.depth,"Lost! Pull the chain or find a landmark." if state.journey.lost else ("Visit a place on foot to unlock quick travel." if state.depth==0 else "North is up. Only remembered passages appear."),false,403 if state.depth==0 else 564)
	var dims:=Vector2i(state.map[0].length(),state.map.size())
	for y in dims.y:
		for x in dims.x:
			if state.journey.lost and (absf(x-state.x)>1 or absf(y-state.y)>1):continue
			if state.depth>0 and not state.floor.seen.has([float(x),float(y)]):
				continue
			var mark:String=state.map[y][x]
			var pitch:=22 if state.depth>0 else 28
			var pos:=Vector2(menu_x+x*pitch,207+y*pitch)
			if state.journey.lost:pos=Vector2(menu_x+195+(x-state.x)*22,335+(y-state.y)*22)
			var color:=Color("634836") if mark=="#" else Color("f8e7bd")
			if mark=="X" and not state.floor.trap.has([float(x),float(y)]):mark="."
			if (mark=="K" and state.floor.cleared) or (mark=="G" and state.floor.gate) or (mark=="B" and state.bells>=state.depth) or (mark=="C" and state.floor.side):mark="."
			if mark=="V" and state.floor.cache:mark="."
			if mark=="O" and state.hero.finds[int(state.depth)]:mark="."
			if mark=="T" and not state.floor.folded:mark="?"
			if x==state.x and y==state.y:
				mark="?" if state.journey.lost else ["▲","▶","▼","◀"][int(state.heading)]
				color=Color("c37d37")
			panel(pos,Vector2(pitch-1,pitch-1),color)
			if mark not in [".","#"]:
				label(mark,pos-Vector2(0,7),pitch,15,Color("332221"),HORIZONTAL_ALIGNMENT_CENTER)
	var legend:="I    Inn        H    Shrine\nP   Shop     A    Bank\nS   The well" if state.depth==0 else "S   Lift        K   Warden     B   Bell\nF   Spring   U   Hearth       V   Chest\nJ    Rope     R   Mirror        D   Riddle\nL   Chain    G   Grille         T   Fold\nC   Hunter  X   Trap     N   Shelter\nQ   Notice   W   White lamp\nZ   Deadly ice    O   Keepsake\n\nCord   •   Up one for ¼ purse."
	label(legend,Vector2(menu_x+437,214),409,19,Color("41291c"))
	option("Close","backui")
	if state.depth>0:
		var weather:="Warm shelter" if state.extra.next==0 else "Cold check in %d min   •   DC %d"%[state.extra.next,state.extra.dc]
		if state.extra.hearth and not state.journey.lost:
			var dx:=int(state.extra.hearth[0]-state.x)
			var dy:=int(state.extra.hearth[1]-state.y)
			weather+="\nHearth   %d %s    %d %s"%[absi(dx),"east" if dx>=0 else "west",absi(dy),"south" if dy>=0 else "north"]
		label(weather,Vector2(menu_x+437,475),418,17,Color("41291c"))
		option("Return cord","recall")
	else:
		for mark in state.journey.visits:
			option(HOST[mark].get_slice(" •",0),"visit "+mark)

func ledger():
	var notes:Array=state.extra.ledger
	if notes.is_empty():
		sheet("Thy little book","Read a brass notice, drink at a fountain or find a white lamp to make thy first entry.")
		option("Back","backui")
		return
	leaf=clampi(leaf,0,notes.size()-1)
	var note:Array=notes[leaf]
	var water:String="Spring untouched"
	if note[3]:water="Saint of "+SAINT[(int(note[0])-1)%14]+"     •     "+["Courage","Silver","Apples","Bandage"][(int(note[0])-1)%4]
	if note.size()>4 and note[4]:water+="\nKeepsake   •   "+note[4]
	sheet("%02d    %s"%[note[0],note[1]],"%s\n\n%s\n\n%d lights sent home    /    %d entries"%[note[2],water,state.extra.saved,notes.size()],false,426)
	option("Earlier","prev_note")
	option("Later","next_note")
	option("Back","backui")

const BENEFITS=["Damage","Reflex","Will","Toughness","Defense","Warmth"]

func kit_page():
	var rows:=[]
	for i in 6:
		var g:Dictionary=state.sheet.gear[i]
		var bonus:int=g.tier*(2 if i==3 else 1)
		rows.append("%s     /     %s     •     %s +%d"%[g.id.capitalize(),g.name,BENEFITS[i],bonus])
	rows.append("\nFine cloaks add Charisma   •   +%d now.  Every second weapon tier adds +1 to hit."%maxi(0,state.cloak-2))
	rows.append("Keepsakes found   %d / 20     •     %s"%[state.hero.relics.size(),state.hero.relics.back() if state.hero.relics else "Seek O on thy map."])
	sheet("Thy six trappings","\n".join(rows),false,523)
	option("Back","journal")

func skill_page():
	var sh:Dictionary=state.sheet
	var rows:=["Human    •    "+sh.feat,"Path    •    "+"    /    ".join(sh.role_feats),"Might %d     Ward %d     Lore %d     •     Reputation %+d"%[state.training[0],state.training[1],state.training[2],sh.reputation]]
	rows.append("Known skills     •     %d ranks each, including thy human choice"%sh.skills[0][1])
	for i in range(0,sh.skills.size(),2):
		var a:Array=sh.skills[i]
		var b:Array=sh.skills[i+1] if i+1<sh.skills.size() else []
		rows.append("%s  %+d"%[a[0],a[2]]+("           /           %s  %+d"%[b[0],b[2]] if b else ""))
	rows.append("Survival resists cold. Search spots glass stairs. Sense Motive can expose a foe.")
	sheet("Feats & skills","\n".join(rows),false,548)
	option("Back","journal")

func draw_sheet():
	var sh:Dictionary=state.sheet
	var a:Array=sh.abilities
	var rows:=[
		"Human   /   %s   •   Level %d   •   %s    /    Conviction %d of %d"%["Wizard" if state.wizard else "Fighter",state.level,state.condition,state.conviction,sh.conviction],
		"STR %+d        DEX %+d        CON %+d        INT %+d        WIS %+d        CHA %+d"%a,
		"Combat %+d    Attack %+d    Defense %d    Toughness %+d"%[sh.base,state.attack,state.defense,state.tough],
		"Fortitude %+d     Reflex %+d     Will %+d     •     %s"%[sh.fort,sh.reflex,sh.will,sh.feat],
		"Wealth %+d     •     %d silver     /     %d banked    •    %.2f%% per day"%[sh.wealth,state.silver,state.bank,sh.rate/100.0],
		"%s     •     Bandages %d     •     Wins %d    /    Hunt marks %d (need %d)"%[sh.gear[0].name,state.bandages,state.hero.victories,state.hero.hunts,sh.need],
		"Fire Shaping strikes or lights a hearth. Lantern Light reveals rooms." if state.wizard else "Drive hits harder. Brace adds warmth and protects against a hit."
	]
	sheet(state.name,"\n".join(rows),false,386,3)
	option("Feats & skills","skills",true)
	option("Equipment","kit")
	option("Roll history","log")
	if not state.foe:
		option("Use bandage","heal")
		option("Discoveries","ledger")
		if state.depth>0:
			option("Return cord","recall")
			option("Lantern Light" if state.wizard else "Brace","talent")
			option("Wait / hunt","wait")
			option("Inspect","inspect")
	option("Back","backui")

func service():
	var detail:String=state.msg
	var menu:String=state.menu
	var title:=menu
	var items: Array=[]
	var y:=245
	match menu:
		"Post","Lamp","After":
			var tale:Array=state.extra.tale
			if menu=="Lamp":
				small_scene(tale[0],tale[2])
				option(tale[3]+("     •    Gain courage" if state.floor.lit else "     •    Warm this floor"),"mercy",true)
				option(tale[4]+"     •    Bank %d silver"%(20+2*state.depth),"money")
				option("Decide later","close")
			else:
				small_scene(tale[0],state.extra.clue,false)
				option("Close","close",true)
			return
		"Inn":
			title="The Lantern Inn"
			detail="“Bed and stew! Only 3 silver. Short? I shall bill the rats.”\nFull recovery by morning. Thy purse holds %d."%state.silver
			items=[["Rest until morning","rest"]]
		"Bank":
			title="Ye Olde Vault"
			detail="Purse %d    /    Bank %d    /    Wealth %+d    /    CHA %+d\n%.2f%% daily   •   Next interest %d   +   %d income\nLast interest %d silver. Fractions carry over."%[state.silver,state.bank,state.sheet.wealth,state.sheet.abilities[5],state.sheet.rate/100.0,state.sheet.interest_next,state.wealth,state.hero.interest]
			items=[["Deposit all","deposit"],["Withdraw all","withdraw"],["Withdraw up to 10","ten"]]
		"Shop":
			title="Kindling & Co.    /    %d silver"%state.silver
			detail=("“Thy purse holds mostly purse.”" if "need more" in state.msg else ("“All blades tested. Hence the missing thumb.”" if "Kindling" in state.msg else state.msg))+"\nDamage, Reflex, Will, Toughness, Defense, warmth.\nFine cloaks also grant Charisma."
			for g in state.sheet.gear:
				if g.tier<4:items.append(["%s   •   %d s"%[g.next,g.price],g.id])
			items.append_array([["Food & water ×3   •   3 s","supplies"],["Bandage   •   4 s","bandage"]])
		"Shrine":
			title="The Thaw    /    Level %d"%state.level
			detail="Bells %d/20    •    Might %d    Ward %d    Lore %d\n"%[state.bells,state.training[0],state.training[1],state.training[2]]
			detail+="Hunt marks %d / %d    •    Wait at a stair to hunt.\n"%[state.hero.hunts,state.sheet.need]
			if state.bells==20 and not state.ended:items.append(["Ring all twenty bells","end"])
			if state.level<=state.bells and state.level<20 and state.hero.hunts<state.sheet.need:
				detail+="A bell alone will not do. Slay %d more wanderers."%(state.sheet.need-state.hero.hunts)
			elif state.level<=state.bells and state.level<20:
				detail+="At three vows each, %s. Ward strengthens Guard. Lore grants both talent boons. Each vow heals."%("Might adds 2 fire damage" if state.wizard else "Might removes Drive’s penalty")
				y=374
				items.append_array([["Might +1","might"],["Ward +1","ward"],["Lore +1","lore"]])
			else:detail+=("All vows taken." if state.level==20 else "“Bring me a bell. I shall make thee slightly less breakable.”")
		"Bell":
			title="Voice %d of twenty"%state.bells
			detail+="\n\n"+("The blue ring lies south of the keepsake at O." if state.depth==1 else "Follow the map back to S, or find the chain at L.")+"\nThe cord climbs one floor for a quarter of thy purse."
			y=351
			items=[]
		"Lift":
			title="The cage lift"
			var last:=mini(20,int(state.bells)+1)
			if state.depth==0:
				items.append(["Descend to floor %d"%last,"floor "+str(last)])
				if state.bells>0:items.append(["Choose a visited floor","depths"])
				detail="“Going down? Splendid! The rope held twice today.”\nVisit the shrine with each new bell."
			else:
				detail="Chains at 5, 10, 15 and 20 run home. Other stops climb one floor. Wait at S to hunt."
				if state.sheet.express:items.append(["Return to Hearthcross","town"])
				else:items.append(["Up to floor %d"%(state.depth-1),"up"])
				if state.depth<last:items.append(["Down to floor %d"%(state.depth+1),"floor "+str(int(state.depth)+1)])
		"Hearth":
			title="A bank of embers"
			detail="Heat this floor and clear one fatigue. The crank takes one hour."
			items=[["Turn the crank","crank"]]
			if state.wizard and state.power:items.append(["Fire Shaping    /    Risk fatigue","fire"])
		"Echo":
			title="A lock with two bells"
			detail=state.extra.lock[0]
			items=[[state.extra.lock[1],"low"],[state.extra.lock[2],"high"]]
			y=342
		"Return":
			title="Call the ferryman?"
			detail=("Home to Hearthcross." if state.sheet.express else "Up one floor.")+" Keep thy bell. Pay %d silver."%int(state.silver/4.0)
			items=[["Pull the cord","recall"]]
		"Treasure":
			y=348
			title="A lost keepsake"
		"Rescue":
			title="You wake at the Lantern"
		"Dawn":
			title="The twentieth voice"
			detail+="\n\n%s    /    %d turns    /    %d rescues\nThe ice in the well cracks. A small brass key floats up.\nSomeone has stamped it with the number 21.\n\nT W E N T Y   B E L O W     •     End of the descent"%[state.name,state.turn,state.falls]
			detail+="\n%d lamps lit for those who came home."%state.extra.saved
			y=498
	sheet(title,detail,menu=="Return" or (state.depth==0 and menu in ["Inn","Bank","Shop","Shrine","Lift"]),maxi(287,y))
	for pair in items:option(pair[0],pair[1],keys.is_empty())
	if state.depth==0 and menu in ["Inn","Bank","Shop","Shrine","Lift"]:option("Any news?","gossip")
	option("Continue" if menu in ["Dawn","Rescue","Bell","Treasure"] else "Back","close")

func gossip():
	var tales:Dictionary={
		"I":["The stew froze last night. Good news! I now sell it by the slice.","Our guests keep ringing bells in their sleep. I charge extra for concerts.","A bell once ordered soup. Paid in change. Tipped poorly."],
		"H":["Fourteen saints, fourteen springs. The same face may greet thee twice.","Frost has reached the church door. The door now knocks back.","I hear a tiny bell beneath the last one. Pray tell me it is a mouse."],
		"P":["Buy a coat before the cold bites. My last customer lost a perfectly good nose.","Hit a troll with thy best trick when its wounds start to mend.","I sold the last kobold a crown. Small head. Great big plans."],
		"A":["Death takes half thy purse. My vault takes no such fee.","I pay thee each new day. Sleep at the inn and see for thyself.","Someone opened a vault in thy name a hundred years ago. Lovely handwriting."],
		"S":["A blue ring can send thee far away. Look at thy map after the jump.","Lost? Pull the cord on thy map. I take one coin in four.","I have counted twenty stops. The rope has twenty-one knots."] }
	var index:=mini(2,int(state.bells/7.0))
	small_scene(HOST[state.tile],tales[state.tile][index])
	option("Much obliged","backui",true)

func depths():
	sheet("The old stops","Choose a floor. The lift always opens at its stair.",false,215)
	for i in range(page*10,mini(int(state.bells),page*10+10)):
		option("Floor %02d"%(i+1),"floor "+str(i+1))
	if state.bells>10:option("More floors","nextpage")
	option("Back","backui")

const KEYS={KEY_J:"ledger",KEY_L:"inspect",KEY_V:"wait",KEY_F:"talent",KEY_W:"forward",KEY_UP:"forward",KEY_S:"back",KEY_X:"back",KEY_DOWN:"back",KEY_A:"left",KEY_LEFT:"left",KEY_D:"right",KEY_RIGHT:"right",KEY_E:"use",KEY_ENTER:"use",KEY_KP_ENTER:"use",KEY_SPACE:"use",KEY_TAB:"map",KEY_I:"journal",KEY_M:"motion",KEY_H:"heal",KEY_ESCAPE:"cancel"}
const PAD={JOY_BUTTON_DPAD_LEFT:"left",JOY_BUTTON_DPAD_RIGHT:"right",JOY_BUTTON_DPAD_UP:"forward",JOY_BUTTON_DPAD_DOWN:"back",JOY_BUTTON_A:"use",JOY_BUTTON_B:"cancel",JOY_BUTTON_X:"map",JOY_BUTTON_Y:"journal",JOY_BUTTON_START:"pause"}
const NUMBERS={8:"forward",4:"left",2:"back",6:"right",5:"use",0:"cancel",9:"upstairs",3:"downstairs"}

func command_for(event:InputEvent)->String:
	if event is InputEventMouseButton and event.pressed:
		input_style="mouse"
		if event.button_index==MOUSE_BUTTON_RIGHT:return "cancel"
	if event is InputEventJoypadButton and event.pressed:
		input_style="controller"
		return PAD.get(event.button_index,"")
	if not event is InputEventKey or not event.pressed or event.echo:return ""
	var key:int=event.keycode
	var number:=-1
	if key>=KEY_0 and key<=KEY_9:
		number=key-KEY_0
	elif key>=KEY_KP_0 and key<=KEY_KP_9:
		number=key-KEY_KP_0
	elif event.physical_keycode>=KEY_KP_0 and event.physical_keycode<=KEY_KP_9:
		number=event.physical_keycode-KEY_KP_0
	if number>=0:
		input_style="pad"
		if number==0:return "cancel"
		if overlay!="" or state.get("menu","")!="":
			if overlay=="Spring" and number==5:return "use"
			return "choice"+str(number)
		if state.get("foe"):
			if number==7:return "retreat"
			if number<=5:return "choice"+str(number)
			return ""
		return NUMBERS.get(number,"")
	input_style="arrows" if key in [KEY_UP,KEY_DOWN,KEY_LEFT,KEY_RIGHT] else "wasd"
	return bindings.get(key,KEYS.get(key,""))

func _unhandled_input(event:InputEvent):
	if busy or closing or ((testing or capturing) and not injecting):return
	if rebinding!="" and event is InputEventKey and event.pressed and not event.echo:
		var code:int=event.keycode
		if code!=KEY_ESCAPE and (code<KEY_A or code>KEY_Z or KEYS.has(code)):return
		if code!=KEY_ESCAPE:
			if rebinding in bindings.values():bindings.erase(bindings.find_key(rebinding))
			bindings[code]=rebinding
			write_prefs()
		rebinding=""
		sync_ui()
		get_viewport().set_input_as_handled()
		return
	var cmd:=command_for(event)
	if cmd=="":return
	if edit and edit.has_focus():
		if cmd=="cancel":edit.release_focus()
		return
	get_viewport().set_input_as_handled()
	if cmd.begins_with("choice"):
		var n:=int(cmd.substr(6))-1
		if n>=0 and n<keys.size():command(keys[n])
		return
	if cmd=="retreat" and state.get("foe") and overlay=="":
		command("retreat")
		return
	if cmd=="cancel":
		command("close" if overlay=="" and state.get("menu","")!="" else ("pause" if overlay=="" else "backui"))
		return
	if overlay!="" or state.get("menu","")!="" or state.get("foe"):
		if cmd in ["forward","back","left","right"] and not keys.is_empty():
			var jump:=grid.columns if is_instance_valid(grid) and grid.is_inside_tree() else 1
			if cmd in ["left","right"] or jump>=keys.size():jump=1
			selection=posmod(selection+(-jump if cmd in ["forward","left"] else jump),keys.size())
			highlight()
		elif cmd=="use" and keys.size():command(keys[selection])
		elif cmd=="motion" or (cmd=="journal" and overlay in ["","Sheet"]) or (cmd=="map" and overlay=="Map") or (cmd=="pause" and overlay==""):command(cmd)
		return
	command(cmd)

func announcement(old:Dictionary,cmd:String)->String:
	if state.menu!="" or state.foe:return ""
	if old.get("foe"):
		if cmd=="retreat":return "A brave retreat! Best done backwards."
		return state.msg
	if cmd.begins_with("forge "):return "Welcome! Find the well south of the square. Tab shows thy map."
	if cmd.begins_with("floor "):return "Three steps east. At the rope, turn right." if state.depth==1 else "Seek the warden. Bring home the bell."
	if cmd=="close" and old.get("menu")=="Bell":return "Home to the shrine! Check thy map for the return cord."
	if cmd in ["left","right","close"]:return ""
	if cmd in ["back","forward"]:
		if state.x==old.get("x") and state.y==old.get("y"):return "The grille is locked." if "grille" in state.msg else "Thou hast found a wall."
		if state.tile in ["L","X","Z"]:return state.msg
		if state.tile=="Q":return state.extra.tale[0]+"   •   A brass notice"
		if state.tile=="W":return "A white lantern! Someone has kept it lit for thee."
		if state.journey.cold_checks>old.journey.cold_checks and state.fatigue>old.fatigue:return "The cold bites. Fatigue rises."
		if subtitles and state.tile=="U":return "The hearth crackles." if state.floor.lit else "The hearth is cold. Light it to warm this floor."
		if state.tile=="K" and state.floor.cleared:return "The warden is gone."
		if state.depth==1 and state.tile=="." and state.x==6 and state.y==1 and subtitles:return "Water splashes to the east."
		if state.depth==1 and state.x==7 and state.y==4:return "A blue ring lies ahead. It may move thee."
		if state.tile=="J" and state.depth==1:return "South for trouble. East for a drink."
		if state.heat==0:return "Thy toes beg for a fire!"
		return ""
	if cmd=="use" and state.depth==0 and state.tile==".":return ""
	return state.msg

func animate(actor: Node3D, pattern: String, loop := false):
	if actor.has_meta("double"):
		pattern={"Idle":"01_","Hit":"26_","Attack":"126","Defeat":"27_"}.get(pattern,pattern)
	if not actor.has_meta("player"):
		return
	var player: AnimationPlayer = actor.get_meta("player")
	if pattern in ["149","125","122","126"]:
		var found:=false
		for id in player.get_animation_list():
			if id.begins_with(pattern):found=true
		if not found:
			pattern=["125","149","138","145","160"][active_model]
	for clip in player.get_animation_list():
		if clip.begins_with(pattern):
			if loop:
				player.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
			player.play(clip,0.08,clampf(player.get_animation(clip).length/.52,1.0,3.5) if pattern=="Attack" else 1.0)
			return

func frame_duel(t: float):
	phase_angle = t
	var offset := facing.cross(Vector3.UP)*2.18*sin(t*PI/2)
	camera.position = focus+offset+Vector3.UP*lerpf(1.55,1.18,t)
	camera.look_at(focus+facing*(1-t)*2.0+Vector3.UP*lerpf(1.55,0.62,t))
	camera.fov = lerpf(70,82,t)
	hero.visible = t>0.14
	enemy.visible = t>0.01

func swing(to: float):
	if quick or testing:
		frame_duel(to)
		return
	var tween := create_tween().set_ease(Tween.EASE_IN_OUT).set_trans(Tween.TRANS_SINE)
	tween.tween_method(frame_duel,phase_angle,to,0.57)
	await tween.finished

func walk(snap: bool):
	var eye := focus+Vector3.UP*1.55
	var yaw := -float(state.heading)*PI/2
	if not snap and not quick and not testing and not view_locked:
		var tween := create_tween().set_ease(Tween.EASE_IN_OUT).set_trans(Tween.TRANS_SINE)
		tween.tween_property(camera,"position",eye,0.20)
		tween.parallel().tween_property(camera,"rotation:y",camera.rotation.y+wrapf(yaw-camera.rotation.y,-PI,PI),0.20)
		await tween.finished
	camera.position = eye
	camera.rotation = Vector3(0,yaw,0)
	camera.fov = 70
	phase_angle = 0
	hero.hide()
	if is_instance_valid(enemy):enemy.hide()

func impact(where:Vector3,fire:bool):
	var spark:=world.anchor(where)
	var light:=OmniLight3D.new()
	light.light_color=Color("ff9d42") if fire else Color("ffe2b6")
	light.light_energy=2.3
	light.omni_range=1.8
	spark.add_child(light)
	var burst:=create_tween().set_parallel(true)
	burst.tween_property(light,"light_energy",0,.18)
	for j in 13:
		var t:=j*TAU/13
		var v:Vector3=facing*cos(t)+Vector3.UP*sin(t)+.28*facing.cross(Vector3.UP)*sin(j*5.7)
		var fleck:=world.cylinder(spark,Vector3.ZERO,.009,.001,.146,0xff8722 if fire else 0xffce68,true)
		fleck.quaternion=Quaternion(Vector3.UP,v.normalized())
		burst.tween_property(fleck,"position",v*(.27+j%4*.087)-Vector3.UP*.12,.23).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
		burst.tween_property(fleck,"scale",Vector3.ZERO,.2).set_delay(.045)
	burst.chain().tween_callback(spark.queue_free)

func strike(power: bool):
	if quick or testing:
		play_sound("fire" if power and state.wizard else "blade")
		if state.msg.contains("Foe hits"):play_sound("hit")
		return
	var cast: bool = power and state.wizard
	var hit:bool=not state.msg.begins_with("You ") or not state.msg.get_slice("/",0).contains("miss")
	if cast:
		play_sound("fire")
		fire_arc()
	weapon.visible=not cast
	animate(hero,"149" if cast else ("125" if power else ("122" if state.wizard else "126")))
	if not cast:
		var cut:=create_tween()
		var angle:=weapon.rotation.x
		cut.tween_property(weapon,"rotation:x",-.34,.07)
		cut.tween_property(weapon,"rotation:x",1.57,.14)
		cut.tween_property(weapon,"rotation:x",angle,.29)
	var origin := hero.position
	var tween := create_tween()
	tween.tween_property(hero,"position",origin+facing*(0.13 if cast else 0.84),0.20)
	tween.tween_property(hero,"position",origin,0.31)
	await get_tree().create_timer(0.21).timeout
	if not cast:play_sound("blade")
	if hit and (not enemy.has_meta("player") or enemy.has_meta("beast")):
		var reaction:=create_tween()
		reaction.tween_property(enemy,"rotation:x",-0.33,0.1)
		reaction.tween_property(enemy,"rotation:x",-1.35 if state.phase=="Walk" else 0.0,0.23)
	if hit:
		animate(enemy,"Defeat" if state.phase=="Walk" else "Hit")
		impact(enemy.position-facing*.18+Vector3.UP*float(enemy.get_meta("height",1.6))*.54,cast)
	step_light.light_color = Color("ff8837") if cast else Color("ffe6be")
	step_light.light_energy = 5.0
	create_tween().tween_property(step_light,"light_energy",1.7,0.29)
	await get_tree().create_timer(0.52 if state.phase=="Walk" else 0.36).timeout
	step_light.light_color = Color("b4ddff")
	weapon.visible=true
	animate(hero,"01_",true)
	if state.phase=="Duel" and not state.msg.contains("Stunned"):
		animate(enemy,"Attack")
		if enemy.has_method("thrust"):enemy.thrust()
		var response:=create_tween()
		var base:=enemy.position
		response.tween_property(enemy,"position",base-facing*(.75 if enemy.get_meta("height",1.65)<1.3 else 1.04),0.22)
		response.tween_property(enemy,"position",base,0.29)
		await get_tree().create_timer(0.22).timeout
		if state.msg.contains("Foe hits"):
			animate(hero,"26_",false)
			play_sound("hit")
		await get_tree().create_timer(0.31).timeout
		animate(enemy,"Idle",true)
		animate(hero,"01_",true)

func command(cmd: String):
	if busy or closing:return
	if cmd.begins_with("bind "):
		rebinding=cmd.substr(5)
		sync_ui()
		return
	rebinding=""
	if cmd in ["mixer","less_music","more_music","less_fx","more_fx","hear"]:
		overlay="Mixer"
		var choice_id:=keys.find(cmd)
		var amount:=10 if cmd.begins_with("more") else -10
		if cmd.ends_with("music"):ensemble.music_volume=clampi(ensemble.music_volume+amount,0,100)
		if cmd.ends_with("fx"):ensemble.effects_volume=clampi(ensemble.effects_volume+amount,0,100)
		ensemble.mix()
		if cmd.ends_with("fx") or cmd=="hear":play_sound("coin")
		write_prefs()
		sync_ui()
		if cmd!="mixer" and choice_id>=0:
			selection=choice_id
			highlight()
		return
	if cmd in ["scale","captions","reset_keys"]:
		if cmd=="scale":large=not large
		elif cmd=="captions":subtitles=not subtitles
		else:bindings.clear()
		write_prefs()
		sync_ui()
		return
	if cmd in ["ledger","prev_note","next_note","keys","pip"]:
		if cmd=="ledger":leaf=maxi(0,state.extra.ledger.size()-1)
		if cmd=="prev_note":leaf=posmod(leaf-1,state.extra.ledger.size())
		if cmd=="next_note":leaf=posmod(leaf+1,state.extra.ledger.size())
		overlay="Keys" if cmd=="keys" else ("Pip" if cmd=="pip" else "Ledger")
		sync_ui()
		return
	if cmd=="gossip":
		overlay="Gossip"
		sync_ui()
		return
	if cmd=="rumor":
		overlay="Rumor"
		sync_ui()
		return
	if cmd in ["upstairs","downstairs"]:
		if state.tile in ["L","S"]:
			await command("use")
			if cmd=="upstairs" and state.depth>0:await command("up")
			elif cmd=="downstairs":
				for key in keys:
					if key.begins_with("floor "):
						await command(key)
						break
		return
	if cmd=="use" and overlay=="" and not state.is_empty() and state.tile=="F" and not state.floor.drank:
		overlay="Spring"
		sync_ui()
		return
	if cmd=="use" and not state.is_empty() and state.tile=="." and state.depth==0 and state.menu=="":
		overlay="Crier"
		sync_ui()
		return
	if cmd in ["origins","done","zero","preset","review"] or cmd.begins_with("take") or cmd.begins_with("add") or cmd.begins_with("gift") or cmd.begins_with("study"):
		var prev_selection:=keys.find(cmd)
		var prior:=overlay
		if cmd=="origins":overlay="Origins"
		if cmd=="review":overlay="Review"
		if cmd.begins_with("gift"):birth_feat=int(cmd.right(1))
		if cmd.begins_with("study"):birth_skill=int(cmd.right(1))
		if cmd=="zero":abilities.fill(0)
		if cmd=="preset":preset()
		if cmd.begins_with("take"):
			var j:=int(cmd.right(1))
			abilities[j]=maxi(0,abilities[j]-1)
		if cmd.begins_with("add") and points_left()>0:
			var j:=int(cmd.right(1))
			abilities[j]=mini(5,abilities[j]+1)
		if cmd=="done" and points_left()==0:overlay="Gifts"
		sync_ui()
		if overlay==prior and prev_selection>=0:
			selection=prev_selection
			highlight()
		return
	if cmd in ["skills","kit"]:
		overlay="Skills" if cmd=="skills" else "Kit"
		sync_ui()
		return
	if cmd.begins_with("slot"):
		birth_feat=0
		birth_skill=0
		abilities.fill(0)
		slot=int(cmd.right(1))+1
		overlay="Replace" if saves[slot-1] else "Create"
		sync_ui()
		return
	match cmd:
		"quit":
			shutdown()
			return
		"roster":
			open_roster()
			return
		"create","fighter","wizard","nextlook","prevlook":
			overlay="Create"
			if cmd in ["fighter","wizard"] and role_wizard!=(cmd=="wizard"):
				role_wizard=cmd=="wizard"
			if cmd in ["nextlook","prevlook"]:choice=posmod(choice+(1 if cmd=="nextlook" else -1),PEOPLE.size())
			preview()
			return
		"begin","start":
			if cmd=="begin" and saves[slot-1]:
				overlay="Confirm"
				sync_ui()
				return
			if points_left()!=0:
				overlay="Origins"
				sync_ui()
				return
			cmd="forge %d %s %d %s %s"%[slot,"wizard" if role_wizard else "fighter",choice,",".join(abilities+[birth_feat,birth_skill]),nickname.replace("\n"," ").replace("\r"," ")]
		"audio":
			quiet=not quiet
			AudioServer.set_bus_mute(0,quiet)
			if not testing and not capturing:
				if quiet:FileAccess.open("user://quiet",FileAccess.WRITE).close()
				else:DirAccess.remove_absolute(ProjectSettings.globalize_path("user://quiet"))
			sync_ui()
			return
		"motion":
			quick=not quick
			if not testing and not capturing:
				if quick:FileAccess.open("user://instant",FileAccess.WRITE).close()
				else:DirAccess.remove_absolute(ProjectSettings.globalize_path("user://instant"))
			sync_ui()
			return
		"map","journal","pause","help","log","depths","nextpage":
			if cmd=="map" and state.get("foe"):return
			var next: String={"map":"Map","journal":"Sheet","pause":"Pause","help":"Help","log":"Log","depths":"Depths","nextpage":"Depths"}[cmd]
			page=1-page if cmd=="nextpage" else 0
			overlay="" if overlay==next and cmd!="nextpage" else next
			sync_ui()
			return
		"backui":
			if overlay=="Roster":
				shutdown()
				return
			if overlay=="Origins":overlay="Create"
			elif overlay=="Gifts":overlay="Origins"
			elif overlay=="Review":overlay="Gifts"
			elif overlay=="Confirm":overlay="Review"
			elif overlay in ["Skills","Kit"]:overlay="Sheet"
			elif overlay in ["Keys","Mixer"]:overlay="Help"
			elif state.is_empty():overlay="Roster"
			elif overlay=="Log":overlay="Sheet"
			elif overlay=="Help":overlay="Pause"
			else:overlay=""
			sync_ui()
			return
	busy=true
	var old:=state
	var next_state:=exchange(cmd)
	if next_state.is_empty():return
	if next_state.has("error"):
		busy=false
		open_roster()
		return
	state=next_state
	ensemble.move_to(int(state.depth),state.foe!=null)
	if state.menu=="Treasure" or (old.get("menu") in ["Shop","Bank"] and old.get("silver")!=state.silver):play_sound("coin")
	elif state.tile=="F" and cmd=="use" and state.floor.drank and not old.floor.drank:play_sound("water")
	elif old.get("depth",state.depth)!=state.depth or cmd=="use" and state.tile=="L":play_sound("chain")
	elif state.journey.lost and not old.get("journey",{}).get("lost",true):play_sound("fold")
	elif state.level>old.get("level",state.level) or state.menu=="Dawn":play_sound("vow")
	elif cmd=="guard":play_sound("guard")
	elif cmd=="fire":play_sound("fire")
	bulletin=announcement(old,cmd)
	overlay=""
	if cmd in ["mercy","money"] and world.lost_boy:world.lost_boy.hide()
	if cmd=="mercy":ring(1.24)
	if state.tile=="F" and not state.floor.drank and not state.foe and old.get("tile")!="F" and cmd in ["forward","back"]:overlay="Spring"
	if state.menu=="Dawn":
		ring(0.5)
		if not testing:
			for beat in 4:
				get_tree().create_timer(0.62+0.55*beat).timeout.connect(ring.bind([0.75,1.0,1.25,1.5][beat]))
	elif state.bells>old.get("bells",state.bells):ring(1.0)
	elif state.tile=="L" and old.get("tile")!="L":ring(1.7,true)
	elif state.level>old.get("level",state.level):ring(0.75)
	if old.get("foe"):
		if cmd in ["power","attack","guard"] and state.menu!="Rescue" and state.turn!=old.turn:
			await strike(cmd=="power")
		if not state.foe:await swing(0)
	var changed:bool=old.get("depth")!=state.depth
	if changed:
		build_place(state.map,int(state.depth))
		set_hero(int(state.look))
	var dest:=Vector3(state.x*5,0,state.y*5)
	var snap:=changed or dest.distance_to(focus)>5.1
	if not snap and dest!=focus:play_sound("step")
	focus=dest
	facing=DIR[int(state.heading)]
	if world.gate:world.gate.visible=not state.floor.gate
	if world.bell:world.bell.visible=state.bells<state.depth
	if world.relic:world.relic.visible=not state.hero.finds[int(state.depth)] and not (state.foe and state.tile=="O")
	if world.purse:world.purse.visible=not state.floor.cache
	if world.hearth:world.hearth.visible=state.floor.lit
	if world.warden:world.warden.visible=not state.floor.cleared and not state.foe
	if world.watcher and world.warden.visible and focus.distance_to(world.warden.position)>0.1:
		world.watcher.look_at(focus,Vector3.UP,true)
	if not old.get("foe") or not state.foe:
		if snap or old.get("heading")!=state.heading or old.get("x")!=state.x or old.get("y")!=state.y:
			await walk(snap)
		if state.foe:
			if is_instance_valid(enemy):enemy.queue_free()
			enemy=world.creature(int(state.foe.kind),int(state.foe.level))
			shade(enemy)
			equip()
			hero.position=focus-facing
			enemy.position=focus+facing*0.97
			hero.look_at(focus,Vector3.UP,true)
			enemy.look_at(focus,Vector3.UP,true)
			animate(hero,"01_",true)
			animate(enemy,"Idle",true)
			await swing(1)
	sync_ui()
	if capturing and state.foe and not state.foe.keeper and state.foe.rounds==0:await shot("wanderer"+str(int(state.foe.kind)))
	busy=false

func shot(name_part: String):
	if not capturing:
		return
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path("res://../.local"))
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path("res://../.local/"+name_part+".png")
	if get_viewport().get_texture().get_image().save_png(path)!=OK:
		fail("Could not save "+name_part)

# Send events through the viewport, including GUI hit testing. Never touch a player slot.
var injecting:=false
func inject(code:int=0,point:=Vector2.ZERO,pad:=-1):
	injecting=true
	var event:InputEvent
	if pad>=0:
		event=InputEventJoypadButton.new()
		event.button_index=pad
	elif code:
		event=InputEventKey.new()
		event.keycode=code
	else:
		var motion:=InputEventMouseMotion.new()
		motion.position=point
		get_viewport().push_input(motion,true)
		event=InputEventMouseButton.new()
		event.button_index=MOUSE_BUTTON_LEFT
		event.position=point
	for press in [true,false]:
		event.pressed=press
		get_viewport().push_input(event,true)
	injecting=false
	await get_tree().process_frame
	while busy and not closing:await get_tree().process_frame

func exercise():
	await shot("roster")
	for cmd in ["slot0","wizard","nextlook"]:
		await command(cmd)
	await shot("create")
	await command("origins")
	await shot("origins")
	await command("add5")
	await command("done")
	if overlay!="Origins" or not state.is_empty() or abilities[5]!=1:
		fail("An incomplete hero escaped creation")
		return
	await command("take5")
	for a in [1,2,3,3,4,4]:await command("add"+str(a))
	await command("done")
	await command("gift1")
	await shot("gifts")
	await command("review")
	await shot("review")
	await command("backui")
	if overlay!="Gifts" or birth_feat!=1 or points_left()!=0:
		fail("Lost hero choices")
		return
	await command("review")
	await command("begin")
	if state.sheet.wealth!=9 or state.tile!="I" or not state.wizard or state.get("save_failed",false):
		fail("Creation failed")
		return
	await shot("town")
	await inject(KEY_RIGHT)
	if state.heading!=2:
		fail("Arrow turn failed")
		return
	await inject(KEY_A)
	await inject(KEY_KP_8)
	if state.tile!="H":
		fail("WASD and keypad route failed")
		return
	await inject(KEY_KP_5)
	await shot("shrine")
	await inject(KEY_ESCAPE)
	await inject(KEY_2)
	if state.tile!="I":
		fail("Number row movement failed")
		return
	await inject(0,Vector2.ZERO,JOY_BUTTON_X)
	if overlay!="Map":
		fail("Controller map failed")
		return
	await inject(0,Vector2.ZERO,JOY_BUTTON_B)
	await inject(0,Vector2(1119,300))
	if state.heading!=2:
		fail("Mouse turn failed")
		return
	await inject(0,Vector2(119,350))
	await inject(0,Vector2(625,659))
	if state.menu!="Inn" or state.heading!=1:
		fail("Mouse action failed")
		return
	await shot("inn")
	await command("gossip")
	await shot("gossip")
	await command("backui")
	await command("close")
	for cmd in ["right","forward","left","forward","use"]:
		await command(cmd)
	await shot("crier")
	await command("backui")
	for cmd in ["right","forward","use"]:
		await command(cmd)
	if state.menu!="Lift":
		fail("Town traversal failed")
		return
	await shot("lift")
	await command("floor 1")
	await shot("walk")
	await inject(KEY_UP)
	await inject(KEY_E)
	if state.menu!="Post":
		fail("Missing opening notice")
		return
	await shot("notice")
	await inject(KEY_ESCAPE)
	await inject(KEY_DOWN)
	for cmd in ["forward","forward","forward","right"]:
		await command(cmd)
	await shot("approach")
	for cmd in ["forward","forward"]:
		await command(cmd)
	if not state.foe or phase_angle!=1:
		fail("Duel transition failed")
		return
	await shot("duel")
	if ensemble.cue!="duel":
		fail("Missing combat score")
		return
	if capturing and args.has("--lineup"):
		enemy.hide()
		for idx in 19:
			var rival:=world.creature(idx,idx+1)
			shade(rival)
			rival.position=enemy.position
			rival.look_at(focus,Vector3.UP,true)
			if not rival.has_meta("player"):push_error("Missing rig %d"%idx)
			await get_tree().create_timer(.14).timeout
			await shot("cast"+str(idx))
			animate(rival,"Attack")
			await get_tree().create_timer(.24).timeout
			await shot("swing"+str(idx))
			rival.queue_free()
		enemy.show()
	var key:=InputEventKey.new()
	key.pressed=true
	key.keycode=KEY_KP_4
	if command_for(key)!="choice4" or keys[3]!="guard":
		fail("Keypad guard mapping failed")
		return
	await command("roster")
	await command("load 1")
	if not state.foe or not hero.visible:
		fail("Combat reload failed")
		return
	await inject(KEY_KP_7)
	if state.y!=2 or state.x!=4 or state.heading!=2 or phase_angle!=0 or ensemble.cue!="bellworks":
		fail("Retreat failed")
		return
	await command("map")
	await shot("map")
	await command("backui")
	await command("journal")
	await shot("hero")
	await command("kit")
	await shot("kit")
	await command("journal")
	await command("skills")
	await shot("skills")
	await command("backui")
	await command("backui")
	for cmd in ["back","left","forward","forward","forward"]:
		await command(cmd)
	await shot("spring")
	if overlay!="Spring" or world.fountain_wall<0:
		fail("Wall spring missing")
		return
	await inject(KEY_KP_5)
	if not state.floor.drank:
		fail("Spring action failed")
		return
	await command("ledger")
	await shot("book")
	await command("backui")
	await command("recall")
	await command("recall")
	if state.depth!=0 or state.tile!="S":
		fail("Recall failed")
		return
	await command("pause")
	await command("help")
	if not "mixer" in keys:
		fail("Sound panel missing")
		return
	await command("mixer")
	await command("less_music")
	await command("more_fx")
	await command("hear")
	await shot("mixer")
	if ensemble.music_volume!=55 or ensemble.effects_volume!=95 or ensemble.cue!="hearth":
		fail("Wrong mix in Hearthcross")
		return
	await command("more_music")
	await command("less_fx")
	await command("backui")
	await command("scale")
	await shot("guide")
	await command("keys")
	await command("bind forward")
	await inject(KEY_P)
	await command("backui")
	await command("backui")
	await command("backui")
	await inject(KEY_P)
	if state.tile!=".":
		fail("Extra key failed")
		return
	await command("map")
	await shot("square")
	await command("visit I")
	await command("rest")
	await travel("A")
	await command("use")
	await shot("bank")
	await command("close")
	await travel("P")
	await command("use")
	await shot("shop")
	if capturing:quick=true
	await command("armor")
	await command("close")
	await travel("S")
	for retry in 25:
		await command("visit I")
		await command("rest")
		await command("visit A")
		await command("withdraw")
		await command("close")
		await command("visit P")
		for item in ["armor","cloak","shield","supplies"]:
			await command(item)
		await command("close")
		await command("visit S")
		await command("floor 1")
		if not await travel("K"):continue
		if not await travel("U"):continue
		await command("use")
		if state.menu=="Hearth":await command("fire" if state.power else "crank")
		if not await travel("O"):continue
		if not state.hero.finds[1]:
			await command("use")
			await shot("relic")
			await command("close")
		if not await travel("B"):continue
		if not state.bells:
			await command("use")
			await shot("firstbell")
			await command("close")
		if not await travel("O"):continue
		while state.heading!=2:await command("right")
		await command("forward")
		await command("forward")
		if state.depth==1:break
		await command("close")
	if state.tile!="L" or not state.journey.lost:
		fail("Return fold failed")
		return
	await command("map")
	await shot("adrift")
	await command("backui")
	await command("use")
	await command("close")
	for retry in 12:
		if await travel("W"):break
		await command("visit I")
		await command("rest")
		await command("visit P")
		for item in ["shield","cloak","armor","supplies"]:
			await command(item)
		await command("close")
		await command("visit S")
		await command("floor 1")
	if state.tile!="W":
		fail("Rescued on the way to Pip")
		return
	await command("use")
	await shot("lamp")
	await command("roster")
	await command("load 1")
	if state.menu!="Lamp" or not keys.has("mercy"):
		fail("Pending choice failed to load")
		return
	await command("mercy")
	await command("close")
	if not await travel("L"):
		await command("visit S")
		await command("close")
	else:
		await command("use")
		await command("town")
	await command("forward")
	await command("use")
	await command("pip")
	await shot("pip")
	await command("backui")
	await command("visit H")
	await command("lore")
	if state.level!=2 or state.extra.saved!=1 or not world.people.has("pip"):
		fail("First floor homecoming failed")
		return
	print("PASS | first bell, fold, lamp reload, homecoming, vow and extra key")
	print("PASS | roster, arrows, WASD, keypad, number row, controller map, mouse, town, lift, duel, guard, reload, retreat, map, spring, recall")
	shutdown()

# The test uses the same commands and save files as an ordinary run.
func route(target: String) -> Array:
	var start:=Vector2i(int(state.x),int(state.y))
	var paths:Dictionary={start:[]}
	var work: Array[Vector2i]=[start]
	while not work.is_empty():
		var p:Vector2i=work.pop_front()
		if state.map[p.y][p.x]==target:return paths[p]
		for h in 4:
			var q:Vector2i=p+[Vector2i.UP,Vector2i.RIGHT,Vector2i.DOWN,Vector2i.LEFT][h]
			if paths.has(q) or state.map[q.y][q.x] in ["#","T"] or state.map[q.y][q.x]=="G" and not state.floor.gate:continue
			paths[q]=paths[p]+[h]
			work.append(q)
	return []

func travel(target: String) -> bool:
	var d:int=state.depth
	for h in route(target):
		while int(state.heading)!=h:
			await command("right")
		await command("forward")
		var turns:=0
		while state.foe:
			if turns>100:
				fail("Stalled in combat")
				return false
			var move:="power" if state.power else "attack"
			if state.health.disabled and state.conviction>0:move="rally"
			await command(move)
			turns+=1
		if state.depth!=d:
			await command("close")
			return false
		if state.condition!="Sound" and state.bandages>0:await command("heal")
		await get_tree().process_frame
	if state.tile!=target:
		fail("Route failed to "+target)
		return false
	return true

func campaign():
	for role_id in 2:
		await command("slot"+str(role_id))
		await command("wizard" if role_id else "fighter")
		await command("origins")
		await command("preset")
		await command("done")
		await command("review")
		await command("begin")
		for d in range(1,21):
			for attempt in 30:
				await travel("I")
				await command("use")
				await command("rest")
				await travel("A")
				await command("use")
				await command("withdraw")
				await command("close")
				await travel("P")
				await command("use")
				for item in ["armor","cloak","shield","weapon","ring","boots","supplies","bandage"]:
					if keys.has(item):await command(item)
				await command("close")
				await travel("S")
				await command("use")
				await command("floor "+str(d))
				while state.depth>0 and state.hero.hunts<state.sheet.need:
					await command("wait")
					while state.foe:
						await command("rally" if state.health.disabled and state.conviction>0 else ("power" if state.power else "attack"))
				if state.depth==0:
					await command("close")
					continue
				if state.power:await command("talent")
				if world.fountain_wall<0 or not world.watcher or not world.warden.is_ancestor_of(world.watcher):
					fail("Missing alcove or warden on "+str(d))
					return
				if not await travel("K"):continue
				if not await travel("B"):continue
				await command("use")
				if state.bells!=d or state.get("save_failed",false):
					fail("Lost progress on floor "+str(d))
					return
				await command("close")
				if await travel("S"):
					while state.depth>0:
						await command("use")
						await command("up")
				await travel("H")
				await command("use")
				if d==20:
					await command("end")
					if not state.ended or state.menu!="Dawn":
						fail("Missing ending")
						return
				else:
					await command(["might","lore","ward"][d%3])
				await command("close")
				print("Path ",role_id," • floor ",d," • turns ",state.turn)
				break
			if state.bells!=d or state.level!=mini(20,d+1):
				fail("Failed to complete "+str(d))
				return
		await command("roster")
	print("PASS | Fighter and Wizard completed the twenty-floor campaign")
	shutdown()
