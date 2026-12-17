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
var sounds := {}
var hand_skeleton: Skeleton3D
var hand_index := -1
var weapon: Node3D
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
	layout()
	get_tree().auto_accept_quit = false
	add_child(echo)
	add_child(peal)
	peal.stream = bell_sound()
	peal.volume_db = -12
	for sound in ["step","blade","fire","hit"]:
		var fx:=AudioStreamPlayer.new()
		add_child(fx)
		fx.stream=effect(sound)
		fx.volume_db=-18 if sound!="step" else -24
		sounds[sound]=fx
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
	process_info = OS.execute_with_pipe(exe,[folder])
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
	peal.stop()
	for sound in sounds.values():sound.stop()
	echo.stop()
	# Let the mixer release active voices before the project is unloaded.
	await get_tree().create_timer(0.18).timeout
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
	pipe.store_line(cmd)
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

func shade(actor: Node3D):
	var node := world.cylinder(actor,Vector3.UP*0.01,0.36,0.36,0.012,0x0c121b)
	node.scale.z=1.37
	node.material_override=world.paint(0x0c121b).duplicate()
	node.material_override.transparency=BaseMaterial3D.TRANSPARENCY_ALPHA
	node.material_override.albedo_color=Color("070b12aa")

func build_place(rows: Array, depth: int):
	var old := world
	remove_child(old)
	old.queue_free()
	world=World.new()
	add_child(world)
	world.make(rows,depth)
	active_model=-1
	hero=null
	enemy=null
	sky.environment.background_color=Color("483949") if depth==0 else Color("0e1826")
	sky.environment.ambient_light_color=Color("ffdeb4") if depth==0 else Color("a5bedf")
	step_light.light_color=Color("ffe6be") if depth==0 else Color("b4ddff")

func open_roster():
	var answer := exchange("slots")
	if not answer.has("slots"):
		return
	saves=answer.slots
	state={}
	overlay="Roster"
	page=0
	build_place(["#####","#...#","#...#","#####"],0)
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


func effect(sound: String) -> AudioStreamWAV:
	var stream:=AudioStreamWAV.new()
	stream.mix_rate=22050
	stream.format=AudioStreamWAV.FORMAT_16_BITS
	var samples:=PackedByteArray()
	samples.resize(22050)
	var rng:=RandomNumberGenerator.new()
	rng.seed=315
	var filtered:=0.0
	for i in 11025:
		var t:=i/22050.0
		var noise:=rng.randf_range(-1,1)
		filtered=lerpf(filtered,noise,0.19)
		var v:=0.0
		match sound:
			"step":v=(filtered+0.4*sin(TAU*t*(92-92*t)))*exp(-22*t)
			"blade":v=(0.18*sin(TAU*t*1543)+0.31*sin(TAU*t*989)+0.38*noise)*exp(-11*t)
			"hit":v=(0.7*sin(TAU*t*(155-240*t))+filtered)*exp(-17*t)
			"fire":v=(filtered+0.24*sin(TAU*t*(78+240*t)))*sin(2*PI*t)
		samples.encode_s16(i*2,int(clampf(v,-1.0,1.0)*30000))
	stream.data=samples
	return stream

func play_sound(sound: String):
	if testing:return
	var fx: AudioStreamPlayer=sounds[sound]
	fx.pitch_scale=randf_range(0.92,1.06)
	fx.play()

func equip():
	if is_instance_valid(weapon):weapon.queue_free()
	weapon=Node3D.new()
	hero.add_child(weapon)
	var length:=0.35+float(state.weapon)*0.13
	world.cylinder(weapon,Vector3.ZERO,0.029,0.029,0.22,0x4a2e22)
	world.box(weapon,Vector3.UP*0.10,Vector3(0.048,0.043,0.23),0xb57532)
	world.cylinder(weapon,Vector3.UP*0.025-Vector3.UP*0.16,0.05,0.04,0.062,0xe9c879)
	var blade:=world.cylinder(weapon,Vector3.UP*(0.12+length/2),0.055,0.008,length,0x97d9ec if state.weapon==3 else 0xb9c8ce,state.weapon==3)
	blade.scale.x=0.45
	weapon.rotation.x=1.14
	weapon.position=Vector3(-0.32,0.76,0.25)

func _process(_delta: float):
	if not is_instance_valid(weapon) or not hero.visible or hand_index<0:return
	var joint:=hand_skeleton.get_bone_global_pose(hand_index)
	weapon.global_position=hand_skeleton.to_global(joint.origin)+Vector3.DOWN*0.042+facing*0.04

func fire_arc():
	var bolt:=world.anchor(hero.position+Vector3.UP*0.86+facing*0.3)
	for i in 9:
		var gem:=world.box(bolt,Vector3(sin(i)*0.1,cos(i)*0.1,0),Vector3(0.13,0.13,0.13),0xff8837 if i%2==0 else 0xffcd64,true)
		gem.rotation=Vector3(i*0.45,i,0.4)
	var path:=create_tween()
	path.tween_property(bolt,"position",enemy.position+Vector3.UP*0.82,0.21)
	path.parallel().tween_property(bolt,"rotation:y",PI*2,0.21)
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
	l.add_theme_font_size_override("font_size",px)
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
	story=label("",Vector2(40,560),1200,20,PALE,HORIZONTAL_ALIGNMENT_CENTER)

func control(title: String,cmd: String,parent: Control,special := false):
	var b := Button.new()
	b.text = title
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(122,45)
	b.add_theme_font_size_override("font_size",17)
	b.add_theme_color_override("font_color",GOLD if special else PALE)
	for mode in ["normal","hover","pressed"]:
		var style := StyleBoxFlat.new()
		style.bg_color = Color("223446") if mode=="normal" else Color("376077")
		style.border_color = GOLD if special else Color("46627a")
		style.set_border_width_all(1)
		style.set_corner_radius_all(5)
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
	control((str(n)+"    " if n<10 else "")+title,cmd,grid,special)

func sheet(title: String, detail: String, side := false, y := 215, columns := 2):
	menu_x=32 if side else 179
	menu_width=622 if side else 922
	panel(Vector2(menu_x,32),Vector2(menu_width,656),Color("08121af8"))
	panel(Vector2(menu_x,32),Vector2(menu_width,2),GOLD)
	menu_x+=32
	menu_width-=64
	label("T W E N T Y   B E L O W",Vector2(menu_x,56),menu_width,16,GOLD)
	label(title,Vector2(menu_x,101),menu_width,32,PALE)
	var note:=label(detail,Vector2(menu_x,156),menu_width,18,COOL)
	note.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	grid=GridContainer.new()
	grid.position=Vector2(menu_x,y)
	grid.size=Vector2(menu_width,0)
	grid.columns=columns
	grid.add_theme_constant_override("h_separation",10)
	grid.add_theme_constant_override("v_separation",9)
	grid.z_index=4
	ui.add_child(grid)
	label("D-pad   Choose      /      A   Confirm      /      B   Back",Vector2(menu_x,630),menu_width,15,COOL)

func sync_ui():
	for child in ui.get_children():
		ui.remove_child(child)
		child.queue_free()
	keys.clear()
	key_buttons.clear()
	selection=0
	edit=null
	story=label("",Vector2(40,565),1200,21,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	if overlay=="Roster":
		sheet("The well is ringing","Recover twenty bells. Bring their voices home.\nThree heroes can share this machine.",true,254,1)
		for i in 3:
			option(saves[i] if saves[i] else "New adventurer   /   Slot "+str(i+1),"slot"+str(i),saves[i]!="")
		option("Controls and settings","help")
		option("Quit to Windows","quit")
	elif overlay=="Replace":
		sheet("Character "+str(slot),saves[slot-1],true,233,1)
		if saves[slot-1]!="Unreadable save":
			option("Continue","load "+str(slot),true)
		option("Create a replacement","create")
		option("Back","roster")
	elif overlay=="Create":
		sheet("Choose your path","Both paths start in clothes with a dagger and 12 silver.\nAppearance is independent of your path.",true,318)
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
		option("Replace save?" if saves[slot-1] else "Enter town","begin",true)
		option("Back","roster")
		label("Wizard   /   Fire Shaping, strong Will" if role_wizard else "Fighter   /   Driving strike, high Toughness",Vector2(menu_x,502),menu_width,19,GOLD)
	elif overlay=="Confirm":
		sheet("Replace this adventurer?",saves[slot-1]+"\nThe old journey will be lost.",true,263)
		option("Keep save","roster")
		option("Replace permanently","start")
	elif overlay=="Help":
		sheet("Field guide","W / S or up / down   Walk one square.    A / D or left / right   Turn.    E   Interact.\nTab   Map     I   Character     H   Bandage     M   Motion     Esc   Menu or back\n\nFight with 1–5. D-pad walks, A interacts, X maps, Y opens the journal. In menus use the D-pad and A, or click and use number keys. Start opens the pause menu.\n\nWater every 14 turns, food every 20. Freezing costs a Toughness save every fourth turn. Rally to ease fatigue or pain. Dying costs half your purse and a day.\n\nFind the warden, claim the bell and return to the shrine. Every action saves automatically. Your bank earns silver at midnight.",false,506)
		option("Use smooth motion" if quick else "Use instant motion","motion")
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
		sheet("Rolls and discoveries","\n".join(state.log.slice(-6)),false,558)
		option("Back","journal")
	elif state.menu!="":
		service()
	else:
		hud()
	if overlay=="Create" and role_wizard:selection=1
	if keys.size()>0 and (overlay!="" or state.get("menu","")!="" or state.get("phase")=="Duel"):
		highlight()
	if state.get("save_failed",false):
		panel(Vector2(0,0),Vector2(1280,43),Color("801e27"))
		label(state.msg,Vector2(15,2),1250,17,PALE)

func highlight():
	for i in key_buttons.size():
		key_buttons[i].self_modulate=Color(1.55,1.48,1.27) if i==selection else Color.WHITE

func hud():
	panel(Vector2.ZERO,Vector2(1280,65),INK)
	panel(Vector2(0,64),Vector2(1280,1),GOLD)
	label("T W E N T Y   B E L O W",Vector2(22,13),280,18,GOLD)
	var title := "%s    /    %02d    /    %s"%[state.title,state.depth,["NORTH","EAST","SOUTH","WEST"][int(state.heading)]]
	if state.foe:
		title="%s    /    Lv %d    /    Defense %d"%[state.foe.name,state.foe.level,state.foe.defense]
	label(title,Vector2(287,13),700,21,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	label("%s   •   Lv %d   •   %d s"%[state.name,state.level,state.silver],Vector2(950,13),307,17,COOL,HORIZONTAL_ALIGNMENT_RIGHT)
	panel(Vector2(0,531),Vector2(1280,189),INK)
	panel(Vector2(0,531),Vector2(1280,1),GOLD)
	var details := "%s     •     Fatigue %d/4     •     Warmth %d  (−%d)     •     Food %d    Water %d     •     Bells %d/20     •     %s"%[state.condition,state.fatigue,state.heat,state.chill,state.food,state.water,state.bells,date_text()]
	if state.foe:
		var t:Dictionary=state.foe.track
		details="%s     /     Fatigue %d     /     Conviction %d     /     Warmth %d        •        Foe     %d hurt    %d wounded"%[state.condition,state.fatigue,state.conviction,state.heat,t.hurt,t.wounds]
	if state.foe and int(state.foe.rounds)%3==2:
		var threat: String=["Cutpurse","Cutpurse","Crush","Cutpurse","Dread","Regrowth","Crush","Dread","Dread","Crush","Crush","Crush","Dread","Frostfire","Frostfire"][int(state.foe.kind)]
		details+="   /   "+threat+" coming! Guard or rally."
	label(details,Vector2(20,536),1240,17,COOL if state.heat>20 else Color("ff9766"),HORIZONTAL_ALIGNMENT_CENTER)
	story=label(state.msg,Vector2(18,572),1244,18,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	story.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	actions=HBoxContainer.new()
	actions.position=Vector2(18,630)
	actions.size=Vector2(1244,60)
	actions.add_theme_constant_override("separation",8)
	actions.z_index=4
	ui.add_child(actions)
	if state.foe:
		control("1   Strike","attack",actions)
		control("2   Fire Shaping" if state.wizard else "2   Drive","power",actions,state.power)
		control("3   Retreat","retreat",actions)
		control("4   Guard","guard",actions)
		control("5   Rally","rally",actions)
	else:
		for pair in [["A   Left","left"],["W   Step","forward"],["S   Back","back"],["D   Right","right"]]:
			control(pair[0],pair[1],actions)
		var verb:String={"I":"Inn","S":"Lift","H":"Shrine","A":"Bank","P":"Shop","B":"Bell","L":"Chain","F":"Drink","V":"Purse","U":"Hearth","R":"Mirror","D":"Inspect"}.get(state.tile,"Look")
		control("E   "+verb,"use",actions,true)
		control("Tab   Map","map",actions)
	control("I   Hero","journal",actions)
	control("Esc   Menu","pause",actions)

func draw_map():
	sheet(state.title+"    /    %02d"%state.depth,"North is up. Only remembered passages appear.",false,564)
	var dims:=Vector2i(state.map[0].length(),state.map.size())
	for y in dims.y:
		for x in dims.x:
			if state.depth>0 and not state.floor.seen.has([float(x),float(y)]):
				continue
			var mark:String=state.map[y][x]
			var pos:=Vector2(menu_x+x*26,207+y*26)
			var color:=Color("293b4a") if mark=="#" else Color("647787")
			if mark=="X" and not state.floor.trap.has([float(x),float(y)]):mark="."
			if mark=="K" and state.floor.cleared:mark="."
			if mark=="V" and state.floor.cache:mark="."
			if mark=="T" and not state.floor.folded:mark="?"
			if x==state.x and y==state.y:
				mark=["▲","▶","▼","◀"][int(state.heading)]
				color=Color("c37d37")
			panel(pos,Vector2(24,24),color)
			if mark not in [".","#"]:
				label(mark,pos-Vector2(0,6),24,16,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	var legend:="I    Inn        H    Shrine\nP   Shop     A    Bank\nS   The well" if state.depth==0 else "S   Lift        K   Warden     B   Bell\nF   Spring   U   Hearth       V   Purse\nJ    Rope     R   Mirror        D   Riddle\nL   Chain    G   Grille         T   Fold\nC   Hunter  X   Trap\n\nThe mirror can mark distant rooms.\nThe return cord costs a quarter\nof the silver in your purse."
	label(legend,Vector2(menu_x+437,214),409,19,COOL)
	option("Close","backui")
	if state.depth>0:option("Return cord","recall")

func draw_sheet():
	var job:="Wizard" if state.wizard else "Fighter"
	var outfit:="%s  /  %s  /  Coat +%d"%[["Dagger","Short blade","Falchion","Sun steel"][int(state.weapon)],["Clothes","Leather","Mail","Plate"][int(state.armor)],state.cloak]
	var detail:="%s    •    Level %d     /     %s     /     %d silver     /     %d banked\n%s\n\nAttack %+d    Defense %d    Toughness %+d    Conviction %d\nMight %d    Ward %d    Lore %d     /     %d bandages\n\n%s\n\n%s"%[job,state.level,state.condition,state.silver,state.bank,outfit,state.attack,state.defense,state.tough,state.conviction,state.training[0],state.training[1],state.training[2],state.bandages,"Fire Shaping trades fatigue risk for accuracy and heat." if state.wizard else "Drive trades two points of accuracy for four extra damage.","Guard gives +4 defense and −3 attack. Rally spends one Conviction to recover."]
	sheet(state.name,detail,false,447)
	option("Roll history","log")
	option("Back","backui",true)
	if not state.foe:
		option("Use bandage","heal")
		if state.depth>0:option("Return cord","recall")

func service():
	var detail:String=state.msg
	var menu:String=state.menu
	var title:=menu
	var items: Array=[]
	var y:=245
	match menu:
		"Inn":
			title="The Lantern Inn"
			detail="A bed, hot food and full recovery until tomorrow morning.\nPay up to 3 silver. The innkeeper covers the difference.   •   Purse %d"%state.silver
			items=[["Rest until morning","rest"]]
		"Bank":
			title="The vault"
			detail="Purse %d    /    Bank %d    /    Income %d silver per day\n%s"%[state.silver,state.bank,state.wealth,state.msg]
			items=[["Deposit all","deposit"],["Withdraw all","withdraw"],["Withdraw up to 10","ten"]]
		"Shop":
			title="Kindling & Co.    /    %d silver"%state.silver
			detail=state.msg+"\nGear is equipped immediately. Supplies are used automatically."
			items=[["Food +3 and water +3    •    3 s","supplies"],["Bandage    •    4 s","bandage"]]
			if state.weapon<3:items.append(["Blade +1 damage    •    %d s"%(10+15*state.weapon),"weapon"])
			if state.armor<3:items.append(["Armor +2 Toughness    •    %d s"%(12+18*state.armor),"armor"])
			if state.cloak<3:items.append(["Coat −1 cold    •    %d s"%(14+18*state.cloak),"cloak"])
		"Shrine":
			title="Shrine of the Thaw    /    Level %d"%state.level
			detail="Bells %d/20    •    Might %d    Ward %d    Lore %d\n"%[state.bells,state.training[0],state.training[1],state.training[2]]
			if state.bells==20:items.append(["Ring all twenty bells","end"])
			if state.level<=state.bells and state.level<20:
				detail+="Choose a vow. Every level improves attack and restores you.\nEvery third Might boosts attacks and melee damage. Every second Ward helps defense and every third adds Toughness. Lore helps traps, fatigue and cold."
				y=309
				items.append_array([["Might +1","might"],["Ward +1","ward"],["Lore +1","lore"]])
			else:detail+=("All vows taken." if state.level==20 else "Bring another bell to earn your next level.")
		"Bell":
			title="Voice %d of twenty"%state.bells
			detail+="\n\n"+("Retrace your steps or try the blue glow to the south." if state.depth==1 else "Follow the map back to S, or find the chain at L.")+"\nThe return cord costs a quarter of your purse."
			y=351
			items=[]
		"Lift":
			title="The cage lift"
			var last:=mini(20,int(state.bells)+1)
			if state.depth>0:items.append(["Return to Hearthcross","town"])
			if state.bells<20:items.append(["Descend to floor %d"%last,"floor "+str(last)])
			if state.bells>0:items.append(["Choose a visited floor","depths"])
			if menu=="Lift":detail="The lift remembers your deepest bell. Advance at the shrine between descents."
		"Hearth":
			title="A bank of embers"
			detail="Heat this floor and clear one fatigue. The crank takes one hour."
			items=[["Turn the crank","crank"]]
			if state.wizard and state.power:items.append(["Fire Shaping    /    Risk fatigue","fire"])
		"Echo":
			title="The liar's bell"
			detail="The heavier bell tells the truth. The lighter always lies.\n"+("Low says both are the same weight. High says they differ." if int(state.depth)%2==1 else "High says both are the same weight. Low says they differ.")
			items=[["Ring the heavy one    /    Low","low"],["Ring the heavy one    /    High","high"]]
		"Return":
			title="Call the ferryman?"
			detail="Keep your bell. Pay %d silver from your purse."%int(state.silver/4.0)
			items=[["Pull the cord","recall"]]
		"Rescue":
			title="You wake at the Lantern"
		"Dawn":
			title="The twentieth voice"
			detail+="\n\n%s    /    %d turns    /    %d rescues\nThe ice in the well cracks. A small brass key floats up.\nSomeone has stamped it with the number 21.\n\nT W E N T Y   B E L O W     •     End of the descent"%[state.name,state.turn,state.falls]
			y=434
	sheet(title,detail,false,y)
	for pair in items:option(pair[0],pair[1],keys.is_empty())
	option("Continue" if menu in ["Dawn","Rescue","Bell"] else "Back","close")

func depths():
	sheet("The old stops","Choose a floor. The lift always opens at its stair.",false,215)
	for i in range(page*10,mini(int(state.bells),page*10+10)):
		option("Floor %02d"%(i+1),"floor "+str(i+1))
	if state.bells>10:option("More floors","nextpage")
	option("Back","backui")

const KEYS={KEY_W:"forward",KEY_UP:"forward",KEY_S:"back",KEY_DOWN:"back",KEY_A:"left",KEY_LEFT:"left",KEY_D:"right",KEY_RIGHT:"right",KEY_E:"use",KEY_ENTER:"use",KEY_TAB:"map",KEY_I:"journal",KEY_M:"motion",KEY_H:"heal",KEY_ESCAPE:"cancel"}
const PAD={JOY_BUTTON_DPAD_LEFT:"left",JOY_BUTTON_DPAD_RIGHT:"right",JOY_BUTTON_DPAD_UP:"forward",JOY_BUTTON_DPAD_DOWN:"back",JOY_BUTTON_A:"use",JOY_BUTTON_B:"cancel",JOY_BUTTON_X:"map",JOY_BUTTON_Y:"journal",JOY_BUTTON_START:"pause"}

func _unhandled_input(event: InputEvent):
	if busy or closing or testing or capturing:return
	var cmd: String=""
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode>=KEY_1 and event.keycode<=KEY_9:
			var index:=int(event.keycode-KEY_1)
			if index<keys.size() and (overlay!="" or state.get("menu","")!="" or state.get("foe")):
				command(keys[index])
			return
		cmd=KEYS.get(event.keycode,"")
	elif event is InputEventJoypadButton and event.pressed:
		cmd=PAD.get(event.button_index,"")
	if cmd=="":return
	if edit and edit.has_focus():
		if cmd=="cancel":edit.release_focus()
		return
	if cmd=="cancel":
		command("close" if overlay=="" and state.get("menu","")!="" else ("pause" if overlay=="" else "backui"))
		return
	if overlay!="" or state.get("menu","")!="" or state.get("foe"):
		if cmd in ["forward","back","left","right"]:
			var jump:=grid.columns if is_instance_valid(grid) and grid.is_inside_tree() else 1
			if cmd in ["left","right"] or jump>=keys.size():jump=1
			selection=posmod(selection+(-jump if cmd in ["forward","left"] else jump),keys.size())
			highlight()
		elif cmd=="use" and keys.size():command(keys[selection])
		elif cmd=="motion" or (cmd=="journal" and overlay in ["","Sheet"]) or (cmd=="map" and overlay=="Map") or (cmd=="pause" and overlay==""):command(cmd)
		return
	command(cmd)

func animate(actor: Node3D, pattern: String, loop := false):
	if not actor.has_meta("player"):
		return
	var player: AnimationPlayer = actor.get_meta("player")
	for clip in player.get_animation_list():
		if clip.begins_with(pattern):
			if loop:
				player.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
			player.play(clip,0.08)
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
	if not snap and not quick and not testing:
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

func strike(power: bool):
	if quick or testing:
		return
	var cast: bool = power and state.wizard
	var hit:bool=not state.msg.begins_with("You ") or not state.msg.get_slice("/",0).contains("miss")
	if cast:
		play_sound("fire")
		fire_arc()
	weapon.visible=not cast
	animate(hero,"149" if cast else ("125" if power else ("122" if state.wizard else "126")))
	var origin := hero.position
	var tween := create_tween()
	tween.tween_property(hero,"position",origin+facing*(0.13 if cast else 0.46),0.20)
	tween.tween_property(hero,"position",origin,0.31)
	await get_tree().create_timer(0.21).timeout
	if not cast:play_sound("blade")
	if hit and not enemy.has_meta("player"):
		var reaction:=create_tween()
		reaction.tween_property(enemy,"rotation:x",-0.33,0.1)
		reaction.tween_property(enemy,"rotation:x",-1.35 if state.phase=="Walk" else 0.0,0.23)
	if hit:animate(enemy,"Defeat" if state.phase=="Walk" else "Hit")
	step_light.light_color = Color("ff8837") if cast else Color("ffe6be")
	step_light.light_energy = 5.0
	create_tween().tween_property(step_light,"light_energy",1.7,0.29)
	await get_tree().create_timer(0.52 if state.phase=="Walk" else 0.36).timeout
	step_light.light_color = Color("b4ddff")
	weapon.visible=true
	animate(hero,"01_",true)
	if state.phase=="Duel" and not state.msg.contains("Stunned"):
		animate(enemy,"Attack")
		var response:=create_tween()
		var base:=enemy.position
		response.tween_property(enemy,"position",base-facing*0.55,0.12)
		response.tween_property(enemy,"position",base,0.18)
		await get_tree().create_timer(0.12).timeout
		if state.msg.contains("Foe hits"):
			animate(hero,"26_",false)
			play_sound("hit")
		await get_tree().create_timer(0.21).timeout
		animate(enemy,"Idle",true)
		animate(hero,"01_",true)

func command(cmd: String):
	if busy or closing:return
	if cmd.begins_with("slot"):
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
			if cmd in ["fighter","wizard"]:role_wizard=cmd=="wizard"
			if cmd in ["nextlook","prevlook"]:choice=posmod(choice+(1 if cmd=="nextlook" else -1),PEOPLE.size())
			preview()
			return
		"begin","start":
			if cmd=="begin" and saves[slot-1]:
				overlay="Confirm"
				sync_ui()
				return
			cmd="new %d %s %d %s"%[slot,"wizard" if role_wizard else "fighter",choice,nickname.replace("\n"," ").replace("\r"," ")]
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
			if state.is_empty():overlay="Roster"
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
	overlay=""
	if state.menu=="Dawn":ring(0.5)
	elif state.bells>old.get("bells",state.bells):ring(1.0)
	elif state.tile=="L" and old.get("tile")!="L":ring(1.7,true)
	elif state.level>old.get("level",state.level):ring(0.75)
	if old.get("foe"):
		if cmd in ["power","attack","guard"] and state.menu!="Rescue":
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
	if world.purse:world.purse.visible=not state.floor.cache
	if world.hearth:world.hearth.visible=state.floor.lit
	if world.warden:world.warden.visible=not state.floor.cleared and not state.foe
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
	busy=false

func shot(name_part: String):
	if not capturing:
		return
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path("res://../.local"))
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path("res://../.local/"+name_part+".png")
	if get_viewport().get_texture().get_image().save_png(path)!=OK:
		fail("Could not save "+name_part)

func exercise():
	await shot("roster")
	for cmd in ["slot0","wizard","nextlook"]:
		await command(cmd)
	await shot("create")
	await command("begin")
	if state.tile!="I" or not state.wizard or state.get("save_failed",false):
		fail("Creation failed")
		return
	await shot("town")
	for cmd in ["right","forward","left","forward","right","forward","use"]:
		await command(cmd)
	if state.menu!="Lift":
		fail("Town traversal failed")
		return
	await shot("lift")
	await command("floor 1")
	await shot("walk")
	for cmd in ["forward","forward","forward","right","forward","forward"]:
		await command(cmd)
	if not state.foe or phase_angle!=1:
		fail("Duel transition failed")
		return
	await shot("duel")
	await command("roster")
	await command("load 1")
	if not state.foe or not hero.visible:
		fail("Combat reload failed")
		return
	await command("retreat")
	if state.y!=2 or state.x!=4 or state.heading!=2 or phase_angle!=0:
		fail("Retreat failed")
		return
	await command("map")
	await shot("map")
	await command("backui")
	await command("journal")
	await shot("hero")
	await command("backui")
	for cmd in ["back","left","forward","forward","forward","use"]:
		await command(cmd)
	await shot("spring")
	await command("recall")
	await command("recall")
	if state.depth!=0 or state.tile!="S":
		fail("Recall failed")
		return
	print("PASS | roster, town, lift, duel, reload, retreat, map, spring, recall")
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
			if paths.has(q) or state.map[q.y][q.x] in ["#","T","G"]:continue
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
				for item in ["armor","weapon","cloak","supplies","bandage"]:
					if keys.has(item):await command(item)
				await command("close")
				await travel("S")
				await command("use")
				await command("floor "+str(d))
				if not await travel("K"):continue
				if not await travel("B"):continue
				await command("use")
				if state.bells!=d or state.get("save_failed",false):
					fail("Lost progress on floor "+str(d))
					return
				await command("close")
				if await travel("S"):
					await command("use")
					await command("town")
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
			if state.bells!=d:
				fail("Failed to complete "+str(d))
				return
		await command("roster")
	print("PASS | Fighter and Wizard completed the twenty-floor campaign")
	shutdown()
