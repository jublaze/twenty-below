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
var role: Label
var heading: Label
var story: Label
var actions: HBoxContainer
var status: Label
var step_light := OmniLight3D.new()
var hero: Node3D
var fighter: Node3D
var wizard: Node3D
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
var peal := AudioStreamPlayer.new()
var args := OS.get_cmdline_user_args()

func _ready():
	testing = args.has("--smoke")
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
	var sky := WorldEnvironment.new()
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
	var path := ProjectSettings.globalize_path("res://bellworks.txt")
	var exe := ProjectSettings.globalize_path("res://../engine/target/debug/below")
	if OS.get_name()=="Windows":
		exe+=".exe"
	if not FileAccess.file_exists(exe):
		fail("Rust engine missing. Run Play.cmd from the project folder.")
		return
	process_info = OS.execute_with_pipe(exe,[path])
	if process_info.is_empty():
		fail("Could not start the Rust engine.")
		return
	pipe = process_info.stdio
	world.make(path)
	fighter = world.model("fighter",Vector3.ZERO)
	wizard = world.model("wizard",Vector3.ZERO)
	enemy = world.model("enemy",Vector3.ZERO)
	for model in [fighter,wizard,enemy]:
		model.hide()
		var shade := world.cylinder(model,Vector3.UP*0.01,0.37,0.37,0.01,0x0c121b)
		shade.scale.z = 1.36
		shade.material_override = world.paint(0x0c121b).duplicate()
		shade.material_override.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		shade.material_override.albedo_color = Color("070b12aa")
	enemy.scale = Vector3.ONE * (1.55 if enemy.has_meta("player") else 0.9)
	var spring := world.model("spring",Vector3(36.70,0.65,5))
	spring.rotation.y = -PI/2
	var height := bounds(spring).size.y
	if height>0.01:
		spring.scale=Vector3.ONE*1.62/height
	world.cylinder(world,Vector3(36.70,0.32,5),0.75,0.68,0.65,0x4a5365)
	world.glow_at(Vector3(35,1.9,5),0x72dbff,1.5,4.3)
	await command("look")
	if not busy and (testing or capturing):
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

func bounds(obj: Node3D) -> AABB:
	var result := AABB()
	for instance in obj.find_children("*","MeshInstance3D",true,false):
		var bb: AABB = obj.global_transform.affine_inverse()*instance.global_transform*instance.get_aabb()
		result = result.merge(bb) if result.has_volume() else bb
	return result

func _notification(what: int):
	if what==NOTIFICATION_WM_CLOSE_REQUEST:
		shutdown()

func shutdown():
	if closing:
		return
	closing = true
	peal.stop()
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

func panel(pos: Vector2, size: Vector2, tint: Color):
	var bg := ColorRect.new()
	bg.position = pos
	bg.size = size
	bg.color = tint
	bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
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
	ui.add_child(l)
	return l

func layout():
	panel(Vector2.ZERO,Vector2(1280,66),INK)
	panel(Vector2(0,65),Vector2(1280,1),Color("77634c"))
	label("T W E N T Y   B E L O W",Vector2(30,14),310,19,GOLD)
	heading = label("",Vector2(337,14),606,20,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	role = label("",Vector2(936,14),314,18,COOL,HORIZONTAL_ALIGNMENT_RIGHT)
	panel(Vector2(0,578),Vector2(1280,142),INK)
	panel(Vector2(0,578),Vector2(1280,1),Color("77634c"))
	story = label("",Vector2(28,591),1224,21,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	actions = HBoxContainer.new()
	actions.position = Vector2(10,642)
	actions.size = Vector2(1260,55)
	actions.alignment = BoxContainer.ALIGNMENT_CENTER
	actions.add_theme_constant_override("separation",10)
	ui.add_child(actions)
	panel(Vector2(0,532),Vector2(1280,46),Color("081321bb"))
	status = label("",Vector2(30,536),1220,17,COOL,HORIZONTAL_ALIGNMENT_CENTER)

func button(title: String, cmd: String, special := false):
	var b := Button.new()
	b.text = title
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(158,54)
	b.add_theme_font_size_override("font_size",18)
	b.add_theme_color_override("font_color",GOLD if special else PALE)
	for mode in ["normal","hover","pressed"]:
		var style := StyleBoxFlat.new()
		style.bg_color = Color("223446") if mode=="normal" else Color("376077")
		style.border_color = GOLD if special else Color("46627a")
		style.set_border_width_all(1)
		style.set_corner_radius_all(5)
		style.content_margin_left = 16
		style.content_margin_right = 16
		b.add_theme_stylebox_override(mode,style)
	b.pressed.connect(command.bind(cmd))
	actions.add_child(b)

func sync_ui():
	for child in actions.get_children():
		actions.remove_child(child)
		child.queue_free()
	var who := "Wizard" if state.wizard else "Fighter"
	role.text = who+"    /    "+("20" if state.cache else "0")+" silver"
	heading.text = "THE BELLWORKS     ·     01     /     "+["NORTH","EAST","SOUTH","WEST"][int(state.heading)]
	story.text = state.msg
	var details := "Silver bell in hand" if state.bell else "Find the silver bell"
	status.text = "%s     •     Turn %d     •     M   %s     •     R   Restart"%[details,int(state.turn),"Smooth camera" if quick else "Instant camera"]
	if state.phase=="Duel":
		heading.text = "FROST DRAKE     /     "+["Alert","Hurt","Staggered"][int(state.hits)]
		status.text = "Choose a move     •     Encounter study     •     M   Camera mode"
		button("1    Strike","attack")
		if state.power:
			button("2    Fire Shaping" if state.wizard else "2    Drive","power",true)
		button("3    Retreat","retreat")
	elif state.phase=="Home":
		heading.text = "HOME     /     THE FIRST THAW"
		status.text = "Bell returned     •     %d turns     •     %d silver recovered"%[state.turn,20 if state.cache else 0]
		button("Enter    Descend again","reset",true)
	else:
		button("A    Turn left","left")
		button("W    Forward","forward")
		button("S    Back","back")
		button("D    Turn right","right")
		var verb: String = {"B":"Take bell","S":"Stair","L":"Chain","F":"Drink","V":"Collect"}.get(state.tile,"Look")
		button("E    "+verb,"use",true)
		if state.turn==0:
			button("X    Switch path","role")

const KEYS = {
	KEY_W:"forward",KEY_UP:"forward",KEY_S:"back",KEY_DOWN:"back",
	KEY_A:"left",KEY_LEFT:"left",KEY_D:"right",KEY_RIGHT:"right",
	KEY_E:"use",KEY_ENTER:"use",KEY_X:"role",KEY_M:"motion",KEY_R:"reset",
	KEY_1:"attack",KEY_2:"power",KEY_3:"retreat"
}

func _unhandled_key_input(event: InputEvent):
	if testing or capturing:
		return
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode==KEY_ESCAPE:
			shutdown()
		elif KEYS.has(event.keycode):
			command(KEYS[event.keycode])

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
	fighter.hide()
	wizard.hide()
	enemy.hide()

func strike(power: bool):
	if quick or testing:
		return
	var cast: bool = power and state.wizard
	animate(hero,"149" if cast else ("125" if power else ("122" if state.wizard else "126")))
	var origin := hero.position
	var tween := create_tween()
	tween.tween_property(hero,"position",origin+facing*(0.13 if cast else 0.46),0.20)
	tween.tween_property(hero,"position",origin,0.31)
	await get_tree().create_timer(0.21).timeout
	animate(enemy,"Defeat" if state.phase=="Walk" else "Hit")
	step_light.light_color = Color("ff8837") if cast else Color("ffe6be")
	step_light.light_energy = 5.0
	create_tween().tween_property(step_light,"light_energy",1.7,0.29)
	await get_tree().create_timer(0.52 if state.phase=="Walk" else 0.36).timeout
	step_light.light_color = Color("b4ddff")
	animate(hero,"01_",true)
	if state.phase=="Duel":
		if not power:
			animate(enemy,"Attack")
			await get_tree().create_timer(0.36).timeout
		animate(enemy,"Idle",true)

func command(cmd: String):
	if busy or closing:
		return
	if cmd=="motion":
		quick = not quick
		sync_ui()
		return
	if state.get("phase")=="Duel":
		if not cmd in ["attack","power","retreat","reset"] or (cmd=="power" and not state.power):
			return
	elif cmd in ["attack","power","retreat"]:
		return
	if cmd=="role" and state.turn!=0:
		return
	busy = true
	var old := state
	pipe.store_line(cmd)
	var answer = JSON.parse_string(pipe.get_line())
	if not answer is Dictionary:
		fail("The engine stopped. Close the window and run Play.cmd again.")
		return
	state = answer
	if state.phase=="Home" and old.get("phase")!="Home":
		ring(0.5)
	elif state.bell and not old.get("bell"):
		ring(1.0)
	elif state.tile=="L" and old.get("x")==7:
		ring(1.7,true)
	elif state.gate and not old.get("gate"):
		ring(0.75)
	if old.get("phase")=="Duel" and cmd!="reset":
		if cmd!="retreat":
			await strike(cmd=="power")
		if state.phase!="Duel":
			await swing(0)
	var dest := Vector3(state.x*5,0,state.y*5)
	var snap := old.is_empty() or cmd=="reset" or dest.distance_to(focus)>5.1
	focus = dest
	facing = DIR[int(state.heading)]
	world.gate.visible = not state.gate
	world.bell.visible = not state.bell
	world.purse.visible = not state.cache
	if old.get("phase")!="Duel" or state.phase!="Duel":
		if snap or old.get("heading")!=state.heading or old.get("x")!=state.x or old.get("y")!=state.y:
			await walk(snap)
		if state.phase=="Duel":
			hero = wizard if state.wizard else fighter
			hero.position = focus-facing*1.0
			enemy.position = focus+facing*0.97
			hero.look_at(focus,Vector3.UP,true)
			enemy.look_at(focus,Vector3.UP,true)
			animate(hero,"01_",true)
			animate(enemy,"Idle",true)
			await swing(1)
	sync_ui()
	busy = false

func play(sequence: String):
	for key in sequence:
		await command(KEYS[key.to_upper().unicode_at(0)])

func shot(name_part: String):
	if not capturing:
		return
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path("res://../.local"))
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path("res://../.local/"+name_part+".png")
	if get_viewport().get_texture().get_image().save_png(path)!=OK:
		fail("Could not save "+name_part)

func exercise():
	await shot("walk")
	await play("wwwdww")
	if state.phase!="Duel" or phase_angle!=1 or not fighter.visible:
		fail("Duel transition failed")
		return
	await shot("duel")
	await play("23")
	if state.tile!="." or state.y!=2 or phase_angle!=0 or enemy.visible:
		fail("Retreat failed")
		return
	await play("sawwwe")
	await shot("spring")
	await play("rxwwwdww")
	if not state.wizard or not wizard.visible or fighter.visible:
		fail("Role change failed")
		return
	await shot("wizard")
	await play("21")
	if not camera.position.is_equal_approx(Vector3(20,1.55,15)) or not (-camera.basis.z).is_equal_approx(Vector3.BACK):
		fail("Walk pose was lost")
		return
	await play("awww")
	await shot("bell")
	await play("edw")
	await shot("fold")
	await play("wewwwwe")
	if state.phase!="Home" or not state.bell or not state.gate or state.heading!=0:
		fail("Return failed")
		return
	await shot("home")
	await play("rmwwwass")
	if state.phase!="Duel" or not quick or not camera.position.is_equal_approx(Vector3(22.18,1.18,15)):
		fail("Backwards approach failed")
		return
	await play("111")
	if not (-camera.basis.z).is_equal_approx(Vector3.FORWARD):
		fail("Backwards approach lost heading")
		return
	print("PASS | Godot and Rust | both roles, retreat, spring, duel, bell, fold, home")
	shutdown()
