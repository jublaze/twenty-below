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
var path_id := "fighter"
var bg_idx := 0
var virtue_idx := 5
var vice_idx := 6
var abilities:=[2,2,1,0,1,0]
var birth_feat:=0
var birth_skill:=0
var ironbell_mode:=false
var minimap_on:=true
var show_roll_detail:=false
var info_open:=false
var info_panel:Control=null
var preview_cache:Dictionary={}
var target_ring:Node3D
var paintings:ImageTexture
const ATTRS=["Strength","Dexterity","Constitution","Intelligence","Wisdom","Charisma"]
const PATH_LIST=["fighter","defender","barbarian","bell_knight","ranger","wizard","cleric","psion","bard","thief","assassin"]
const PATH_NAMES=["Fighter","Defender","Frost-Reaver","Bell-Knight","Frost-Strider","Wizard","Cleric","Mind-Seer","Bell-Skald","Thief","Assassin"]
const PATH_DESC={
	"fighter":"Warrior • Swords, Cleave, Power Attack & Determination",
	"defender":"Warrior • Heavy armor, counter-hits & Indomitable",
	"barbarian":"Warrior (Barbarian) • Axe Rage, Endurance & Great Cleave",
	"bell_knight":"Warrior/Adept (Paladin) • Smite Opponent, Cure & Vows",
	"ranger":"Warrior/Adept (Ranger) • Longbow, Wild Empathy & Ranged Pin",
	"wizard":"Adept (INT) • Fire/Cold Shaping, Elemental Blast & The Talent",
	"cleric":"Adept (WIS) • Cure, Ward, Truth-Reading & kind words",
	"psion":"Adept (CHA, Psion) • Psychic Blast, Canny Dodge & Dominate",
	"bard":"Expert/Adept (Bard) • Lute Inspire, Fascinate & Perform",
	"thief":"Expert • Traps, locks, Stealth, Diplomacy & Expertise",
	"assassin":"Expert • Sneak Attack, Assessment, Intimidate & Expertise"
}
const BG_NAMES=["Human","Haffin (Small)","Dvegar","Alfar","Gnodar (Small)","Orig'kar"]
const VIRTUE_NAMES=["Chastity","Temperance","Charity","Diligence","Patience","Kindness","Humility"]
const VICE_NAMES=["Lust","Gluttony","Greed","Sloth","Wrath","Envy","Pride"]
const START_FEATS=["Dodge Focus  •  +1 Defense","Wealthy  •  +4 Wealth","Great Fortitude  •  +2 Fortitude","Iron Will  •  +2 Will","Lightning Reflexes  •  +2 Reflex","Connected  •  +2 Town Diplomacy"]
const START_SKILLS=["Survival  •  stay warm","Search  •  find traps","Sense Motive  •  spot tricks","Diplomacy  •  kind words","Medicine  •  heal","Stealth  •  sneak"]

func preset():
	var spreads:Dictionary={
		"fighter":[2,2,1,0,1,0],
		"defender":[1,1,2,0,1,1],
		"barbarian":[2,1,3,0,0,0],
		"bell_knight":[1,1,1,0,2,1],
		"ranger":[0,3,1,0,2,0],
		"wizard":[0,1,1,2,2,0],
		"cleric":[0,0,1,1,2,2],
		"psion":[0,1,0,0,2,3],
		"bard":[0,1,0,1,1,3],
		"thief":[0,2,0,1,1,2],
		"assassin":[1,2,0,1,1,1]
	}
	abilities=spreads.get(path_id,[2,2,1,0,1,0]).duplicate()

func draft_csv()->String:
	return ",".join(abilities+[birth_feat,birth_skill,bg_idx,virtue_idx,vice_idx,1 if ironbell_mode else 0])

func points_left()->int:
	return 6-abilities.reduce(func(acc,v):return acc+v,0)

func origins():
	var build:=exchange("preview %s %s"%[path_id,draft_csv()])
	if not build.has("sheet"):return
	var stats:Dictionary=build.sheet
	var role:String=stats.path_name
	var line:="Attack %+d     Defense %d     Toughness %+d     Fort %+d     Reflex %+d     Will %+d"%[build.attack,build.defense,build.tough,stats.fort,stats.reflex,stats.will]
	var money:="Wealth %d     •     %.2f%% daily     •     %d trained skills     •     %s"%[stats.wealth,stats.rate/100.0,stats.skills.size(),stats.background]
	if overlay=="Origins":
		sheet("II     Spend thy six points     /     %d left"%points_left(),line+"\n"+money,false,224)
		grid.position.x+=524
		grid.size.x-=524
		grid.add_theme_constant_override("v_separation",4)
		var use_for:=["Hit harder & Climb","Aim, Defense, Stealth & Reflex","Toughness & Fortitude","Skills & Wizard powers","Will, Notice & Cleric powers","Diplomacy, Bluff & Wealth"]
		for j in 6:
			var y:=233+49*j
			label(ATTRS[j],Vector2(menu_x,y),138,19,PALE)
			label("+%d"%abilities[j],Vector2(menu_x+140,y-2),48,21,GOLD)
			label(use_for[j],Vector2(menu_x+194,y),307,18,PALE)
			option("−","take"+str(j))
			option("+","add"+str(j))
		label("Max +5 each. "+stats.background_traits,Vector2(menu_x,530),514,15,GOLD)
		label("Or use the "+role+" pick and tweak it.",Vector2(menu_x,574),517,17,PALE)
		option("Reset","zero")
		option(role+" pick","preset")
		option("Back","backui")
		option("Next   ›" if points_left()==0 else "%d left"%points_left(),"done",points_left()==0)
		key_buttons[-1].disabled=points_left()!=0
	elif overlay=="Gifts":
		sheet("III     Thy Gifts & Nature",line+"\n"+money,false,244)
		label("B O N U S    F E A T",Vector2(menu_x,206),390,15,GOLD)
		label("S K I L L    &    N A T U R E",Vector2(menu_x+434,206),390,15,GOLD)
		for j in 6:
			option(("✓   " if j==birth_feat else "")+START_FEATS[j],"gift"+str(j),j==birth_feat)
			if j<4:option(("✓   " if j==birth_skill else "")+START_SKILLS[j],"study"+str(j),j==birth_skill)
			elif j==4:option("Virtue: "+VIRTUE_NAMES[virtue_idx]+"   ›","next_virtue")
			else:option("Vice: "+VICE_NAMES[vice_idx]+"   ›","next_vice")
		option("Back","backui")
		option("See thy hero   ›","review",true)
	else:
		sheet("IV     "+(nickname.strip_edges() if nickname.strip_edges() else "Hero")+"     /     "+stats.background+" "+role,line+"\n"+money,false,533)
		for j in 6:
			label(ATTRS[j]+"   %+d"%stats.abilities[j],Vector2(menu_x+284*(j%3),228+44*floori(j/3.0)),278,21,GOLD)
		label("Nature: %s / %s    •    Core: %s"%[stats.virtue,stats.vice,stats.core_ability],Vector2(menu_x,326),menu_width,19,COOL)
		label(START_FEATS[birth_feat]+"      /      "+START_SKILLS[birth_skill],Vector2(menu_x,368),menu_width,18,PALE)
		label("   •   ".join(stats.role_feats),Vector2(menu_x,412),menu_width,17,PALE)
		label("Starts with %s, clothes & 12 silver."%stats.gear[0].name,Vector2(menu_x,458),menu_width,19,GOLD)
		option("Back","backui")
		option("Replace save?" if saves[slot-1] else "Enter Hearthcross","begin",true)

var npc_portrait: SubViewport
var npc_portrait_key := ""
var extra_foes: Array[Node3D] = []
var cam_shake := 0.0
var cam_base_pos := Vector3.ZERO

func resolve_npc_portrait() -> Array:
	if state.is_empty(): return []
	var key := ""
	var title := ""
	if overlay == "Pip" or (state.menu == "Lamp" and state.depth == 1):
		key = "pip"; title = "Pip • Lantern-boy"
	elif state.menu == "Return":
		key = "local4"; title = "Ruth • Lift keeper"
	elif state.menu == "Scene" and state.get("scene"):
		var sc: Dictionary = state.scene
		var sp: String = str(sc.get("speaker", ""))
		var p: String = str(sc.get("portrait", "crier"))
		if "Bram" in sp or state.tile == "G":
			key = "npc_bram"; title = sp if sp else "Captain Bram • Watch"
		elif "Vex" in sp or "Peddler" in sp or state.tile == "Y":
			key = "npc_vex"; title = sp if sp else "Vex • Guild Alley"
		elif "Pip" in sp or p == "pip":
			key = "pip"; title = sp if sp else "Pip • Lantern-boy"
		elif "Martha" in sp or state.tile == "N":
			key = "npc_martha"; title = sp if sp else "Widow Martha • Bell Row"
		else:
			var pmap := {"inn":"local0","shrine":"local1","shop":"local2","bank":"local3","lift":"local4","crier":"local5","bram":"npc_bram","vex":"npc_vex","martha":"npc_martha"}
			key = pmap.get(p, "local5")
			title = sp if sp else HOST.get(state.tile, "Hearthcross Folk")
	elif state.depth == 0 and (state.menu in ["Inn","Shop","Bank","Shrine","Lift"] or overlay in ["Crier","Rumor","Gossip"]):
		var tmap := {"I":"local0","H":"local1","P":"local2","A":"local3","S":"local4","M":"local5",".":"local5","G":"npc_bram","Y":"npc_vex","N":"npc_martha"}
		key = tmap.get(state.tile, "")
		title = HOST.get(state.tile, "")
	if key == "": return []
	return [key, title]

func ensure_npc_portrait(key: String) -> Texture2D:
	if testing or DisplayServer.get_name() == "headless": return null
	if npc_portrait_key == key and is_instance_valid(npc_portrait):
		return npc_portrait.get_texture()
	if is_instance_valid(npc_portrait):
		npc_portrait.queue_free()
	npc_portrait_key = key
	npc_portrait = SubViewport.new()
	npc_portrait.size = Vector2i(534, 534)
	npc_portrait.own_world_3d = true
	npc_portrait.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(npc_portrait)
	var stage := World.new()
	npc_portrait.add_child(stage)
	var fig := stage.model(key, Vector3.ZERO)
	stage.play_pose(fig, "Idle")
	fig.rotation.y = -0.18
	var bounds := AABB()
	for mi in fig.find_children("*", "MeshInstance3D", true, false):
		var bb: AABB = fig.global_transform.affine_inverse() * mi.global_transform * mi.get_aabb()
		bounds = bounds.merge(bb) if bounds.has_volume() else bb
	var h: float = maxf(1.2, bounds.size.y) if bounds.has_volume() else 1.85
	var top_y: float = (bounds.position.y + bounds.size.y) if bounds.has_volume() else h
	var eye_y: float = top_y - h * 0.34
	var cam3 := Camera3D.new()
	stage.add_child(cam3)
	cam3.fov = 33.0
	cam3.position = Vector3(0.0, eye_y + 0.06, h * 1.24)
	cam3.look_at(Vector3(0.0, eye_y - 0.04, 0.0), Vector3.UP)
	cam3.current = true
	var warm := DirectionalLight3D.new()
	warm.rotation = Vector3(-0.34, -0.52, 0.0)
	warm.light_color = Color("fff0d4")
	warm.light_energy = 1.25
	stage.add_child(warm)
	var rim := DirectionalLight3D.new()
	rim.rotation = Vector3(-0.18, 2.35, 0.0)
	rim.light_color = Color("9fd2ff")
	rim.light_energy = 0.65
	stage.add_child(rim)
	var bg := Environment.new()
	bg.background_mode = Environment.BG_COLOR
	bg.background_color = Color("1b2734")
	bg.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	bg.ambient_light_color = Color("d8e3f2")
	bg.ambient_light_energy = 0.72
	cam3.environment = bg
	return npc_portrait.get_texture()

func town_portrait():
	var info := resolve_npc_portrait()
	if info.is_empty(): return
	var key: String = info[0]
	var caption: String = info[1]
	var tex := ensure_npc_portrait(key)
	art("frame", 32, 65, 570, 590, GOLD, 0)
	if tex:
		var canvas_rect := TextureRect.new()
		canvas_rect.texture = tex
		canvas_rect.position = Vector2(50, 85)
		canvas_rect.size = Vector2(534, 534)
		canvas_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		canvas_rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
		ui.add_child(canvas_rect)
	else:
		panel(Vector2(50, 85), Vector2(534, 534), Color("16222e"))
	art("rail", 60, 620, 514, 20)
	if caption != "":
		panel(Vector2(50, 574), Vector2(534, 44), Color("0b131ecc"))
		tag_label(caption, Vector2(50, 581), 534, 19, GOLD, true)

var nickname := "Ash"
var calendar := PackedStringArray()
var sky := WorldEnvironment.new()
var page := 0
const PEOPLE = ["fighter","wizard","alyssa","orinda","regis","alley_rogue","hero_barbarian","hero_bell_knight","hero_ranger","hero_psion","hero_bard"]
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
var weapon_mount: BoneAttachment3D
var shoulder_mounts: Array[BoneAttachment3D] = []
var codex_idx := 0
var codex_level := 0
var codex_spin: Node3D
var combat_animating := false
var ambience:=AudioStreamPlayer.new()
var beds:={}
var quiet:=false
var peal := AudioStreamPlayer.new()
var args := OS.get_cmdline_user_args()

func _ready():
	testing = args.has("--smoke") or args.has("--campaign") or args.has("--soak")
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
	step_light.omni_range = 7.5
	step_light.light_color = Color("b4ddff")
	step_light.light_energy = 1.7
	if DisplayServer.get_name()!="headless":
		step_light.shadow_enabled = true
		step_light.shadow_bias = 0.12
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
	elif args.has("--soak"):
		await soak_all_paths()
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
	id=clampi(id,0,PEOPLE.size()-1)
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

func apply_town_sky():
	var thaw: float = clampf(float(state.get("bells", 0)) / 20.0, 0.0, 1.0)
	var hr: int = int(state.get("minutes", 480) / 60.0) % 24
	var bg_base := Color("344056")
	var amb_base := Color("d7c8be")
	var fog_base := Color("484052")
	var amb_e := lerpf(0.50, 0.72, thaw)
	var lamp_e := 1.18
	if hr >= 20 or hr < 6:
		# Moonlit curfew night in Hearthcross
		bg_base = Color("11182b").lerp(Color("22243a"), thaw)
		amb_base = Color("8ea8d4").lerp(Color("c9c4e0"), thaw)
		fog_base = Color("1a2238").lerp(Color("2f2b42"), thaw)
		amb_e = lerpf(0.32, 0.46, thaw)
		lamp_e = 1.68
	elif hr < 9:
		# Crisp winter dawn
		bg_base = Color("47364c").lerp(Color("8a5f50"), thaw)
		amb_base = Color("e8ccb8").lerp(Color("ffe8c2"), thaw)
		fog_base = Color("5c3e4d").lerp(Color("996a56"), thaw)
	elif hr >= 17:
		# Amber-violet dusk
		bg_base = Color("3a263e").lerp(Color("7d4d48"), thaw)
		amb_base = Color("dfb9b2").lerp(Color("ffdaae"), thaw)
		fog_base = Color("4f3145").lerp(Color("8a574b"), thaw)
		lamp_e = 1.42
	else:
		bg_base = Color("2f394e").lerp(Color("7d6254"), thaw)
		amb_base = Color("d8d0c8").lerp(Color("ffebd0"), thaw)
		fog_base = Color("454354").lerp(Color("8d6e5a"), thaw)
	sky.environment.background_color = bg_base
	sky.environment.ambient_light_color = amb_base
	sky.environment.ambient_light_energy = amb_e
	sky.environment.fog_light_color = fog_base
	sky.environment.fog_density = lerpf(0.028, 0.015, thaw)
	step_light.light_energy = lamp_e
	step_light.light_color = Color("ffdda4") if (hr >= 17 or hr < 6) else Color("ffe9c6")

func clear_extra_foes():
	for ef in extra_foes:
		if is_instance_valid(ef): ef.queue_free()
	extra_foes.clear()

func build_place(rows: Array, depth: int):
	air(depth==0)
	ambience.pitch_scale=1.0-0.008*depth
	clear_extra_foes()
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
	if depth==0:
		apply_town_sky()
	else:
		var z:=int(ceil(depth/4.0))
		var bg:Color=[Color("0e1826"),Color("0c1626"),Color("091e27"),Color("1a1328"),Color("201212"),Color("111c2e")][z]
		var fg:Color=[Color("223445"),Color("1c2e42"),Color("143944"),Color("2e2042"),Color("3d1e18"),Color("243850")][z]
		sky.environment.background_color=bg
		sky.environment.ambient_light_color=Color("a5bedf")
		sky.environment.ambient_light_energy=0.52
		sky.environment.fog_light_color=fg
		sky.environment.fog_density=0.029
		step_light.light_energy=1.62
		step_light.light_color=Color("ffcf9e") if z==4 else Color("b4ddff")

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
	if is_instance_valid(weapon_mount):weapon_mount.queue_free()
	weapon_mount=null
	if is_instance_valid(weapon):weapon.queue_free()
	weapon=Node3D.new()
	for sm in shoulder_mounts:
		if is_instance_valid(sm):sm.queue_free()
	shoulder_mounts.clear()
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
			var attached:=false
			if hand_index>=0 and is_instance_valid(hand_skeleton):
				for i in hand_skeleton.get_bone_count():
					if String(hand_skeleton.get_bone_name(i)).ends_with("RightArm" if sign<0 else "LeftArm"):
						var sm:=BoneAttachment3D.new()
						sm.bone_name=hand_skeleton.get_bone_name(i)
						hand_skeleton.add_child(sm)
						sm.add_child(pad)
						pad.position=Vector3(0.0,0.03,0.0)
						shoulder_mounts.append(sm)
						attached=true
						break
			if not attached:
				suit.add_child(pad)
				pad.position=Vector3(sign*0.3,1.025,0)
			cap_piece(pad,Vector3.ZERO,Vector3(0.115,0.082,0.118),metal)
			var edge:=0xd0a057 if state.armor>=3 else 0x9a7146
			cap_piece(pad,Vector3(0,-0.022,0),Vector3(0.12,0.02,0.122),edge)
	if state.hero.shield:
		var shield_parent:Node3D=suit
		var shield_rigged:=false
		if hand_index>=0 and is_instance_valid(hand_skeleton):
			for i in hand_skeleton.get_bone_count():
				if String(hand_skeleton.get_bone_name(i)).ends_with("LeftForeArm"):
					var lm:=BoneAttachment3D.new()
					lm.bone_name=hand_skeleton.get_bone_name(i)
					hand_skeleton.add_child(lm)
					shoulder_mounts.append(lm)
					shield_parent=lm
					shield_rigged=true
					break
		var sh_node:=Node3D.new()
		shield_parent.add_child(sh_node)
		if shield_rigged:
			sh_node.position=Vector3(-0.09,0.14,0.0)
			sh_node.basis=Basis(Vector3(0,-1,0),Vector3(0,0,1),Vector3(-1,0,0))
		else:
			sh_node.position=Vector3(0.36,0.92,0.22)
		var sh_h:float=0.68+float(state.hero.shield)*0.03
		if not world.prop_model("weapon_shield",sh_node,Vector3(0.0,-sh_h*0.5,0.0),sh_h,0.0):
			var disc:=world.cylinder(sh_node,Vector3.ZERO,0.25,0.26,0.04,0x4483a4 if state.wizard else 0x72352a)
			disc.rotation.z=PI/2
			var rim:=TorusMesh.new()
			rim.inner_radius=0.23
			rim.outer_radius=0.27
			world.part(sh_node,rim,Vector3.ZERO,0xe7b65d,state.wizard).rotation.z=PI/2
	var pkey:String=state.sheet.get("path","wizard" if state.wizard else "fighter")
	var wtier:int=int(state.weapon)
	var rigged_hand:bool=hand_index>=0 and is_instance_valid(hand_skeleton)
	if rigged_hand:
		var use_left:bool = (pkey == "ranger")
		var bone_name := hand_skeleton.get_bone_name(hand_index)
		if use_left:
			for bi in hand_skeleton.get_bone_count():
				if String(hand_skeleton.get_bone_name(bi)).ends_with("LeftHand"):
					bone_name = hand_skeleton.get_bone_name(bi)
					break
		weapon_mount=BoneAttachment3D.new()
		weapon_mount.bone_name=bone_name
		hand_skeleton.add_child(weapon_mount)
		weapon_mount.add_child(weapon)
		weapon.position=Vector3(0.0,0.075,0.025)
	else:
		hero.add_child(weapon)
		weapon.position=Vector3(-0.32,0.76,0.25)
	var tip_y:float=0.55
	if pkey=="wizard":
		var staff_len:float=1.30+float(wtier)*0.03
		var mesh_staff:=world.prop_model("weapon_staff",weapon,Vector3.ZERO,staff_len,0.0)
		if mesh_staff:
			mesh_staff.scale.x*=0.40
			mesh_staff.scale.z*=0.40
			mesh_staff.position.y=-staff_len*0.48
			weapon.rotation=Vector3(1.52,0.0,0.0) if rigged_hand else Vector3(0.54,0.0,0.0)
			tip_y=staff_len*0.50
		else:
			weapon.rotation=Vector3(1.52,0.0,0.0) if rigged_hand else Vector3(0.54,0.0,0.0)
			world.cylinder(weapon,Vector3.UP*0.07,0.024,0.038,1.53,0x78412a)
			for h in [-0.66,0.14,0.73,0.82]:
				world.cylinder(weapon,Vector3.UP*h,0.044,0.044,0.044,0xd8a349)
			var circlet:=TorusMesh.new()
			circlet.inner_radius=0.107
			circlet.outer_radius=0.124
			world.part(weapon,circlet,Vector3.UP*0.948,0xd6a552).rotation.z=PI/2
	elif pkey=="cleric":
		var mace_len:float=0.92+float(wtier)*0.04
		var mesh_mace:=world.prop_model("weapon_mace",weapon,Vector3.ZERO,mace_len,0.0)
		if mesh_mace:
			mesh_mace.scale.x*=1.15
			mesh_mace.scale.z*=1.15
			mesh_mace.position.y=-mace_len*0.24
			weapon.rotation=Vector3(1.48,0.0,0.0) if rigged_hand else Vector3(0.54,0.0,0.0)
			tip_y=mace_len*0.72
		else:
			world.cylinder(weapon,Vector3.UP*0.35,0.025,0.032,0.88,0x78412a)
			world.part(weapon,SphereMesh.new(),Vector3.UP*0.80,0xffd066,true).scale=Vector3.ONE*0.18
			weapon.rotation=Vector3(1.48,0.0,0.0) if rigged_hand else Vector3(0.54,0.0,0.0)
	elif pkey=="barbarian":
		var axe_len:float=1.12+float(wtier)*0.05
		var mesh_axe:=world.prop_model("weapon_axe",weapon,Vector3.ZERO,axe_len,0.0)
		if mesh_axe:
			mesh_axe.scale.x*=1.12
			mesh_axe.scale.z*=1.12
			mesh_axe.position.y=-axe_len*0.28
			weapon.rotation=Vector3(1.48,0.0,0.0) if rigged_hand else Vector3(0.65,0.0,0.0)
			tip_y=axe_len*0.68
		else:
			world.cylinder(weapon,Vector3.UP*0.42,0.028,0.028,1.08,0x5a3622)
			world.box(weapon,Vector3(0.10,0.84,0.0),Vector3(0.24,0.26,0.05),0xa4b4c4)
			weapon.rotation=Vector3(1.48,0.0,0.0) if rigged_hand else Vector3(0.65,0.0,0.0)
	elif pkey=="ranger":
		var bow_len:float=1.18+float(wtier)*0.04
		var mesh_bow:=world.prop_model("weapon_bow",weapon,Vector3.ZERO,bow_len,PI*0.5)
		if mesh_bow:
			mesh_bow.position.y=-bow_len*0.50
			weapon.rotation=Vector3(1.54,0.0,0.0) if rigged_hand else Vector3(0.15,0.0,0.0)
			tip_y=bow_len*0.35
		else:
			world.cylinder(weapon,Vector3.ZERO,0.022,0.022,1.12,0x7a4c2a)
			weapon.rotation=Vector3(1.54,0.0,0.0) if rigged_hand else Vector3(0.15,0.0,0.0)
	elif pkey=="psion":
		var orb_len:float=0.40+float(wtier)*0.02
		var mesh_orb:=world.prop_model("weapon_orb",weapon,Vector3.ZERO,orb_len,0.0)
		if mesh_orb:
			mesh_orb.position.y=-orb_len*0.36
			weapon.rotation=Vector3.ZERO
			tip_y=orb_len*0.18
		else:
			world.part(weapon,SphereMesh.new(),Vector3.UP*0.12,0xb464ff,true).scale=Vector3.ONE*0.22
		if DisplayServer.get_name() != "headless":
			var p_glow := OmniLight3D.new()
			p_glow.light_color = Color("c984ff")
			p_glow.light_energy = 1.15
			p_glow.omni_range = 1.85
			weapon.add_child(p_glow)
	elif pkey=="bard":
		var lute_len:float=0.84+float(wtier)*0.03
		var mesh_lute:=world.prop_model("weapon_lute",weapon,Vector3.ZERO,lute_len,0.0)
		if mesh_lute:
			mesh_lute.position.y=-lute_len*0.56
			weapon.rotation=Vector3(1.42,0.0,0.0) if rigged_hand else Vector3(0.45,0.0,0.0)
			tip_y=-lute_len*0.25
		else:
			world.part(weapon,SphereMesh.new(),Vector3.DOWN*0.18,0xc48244).scale=Vector3(0.24,0.34,0.14)
			world.cylinder(weapon,Vector3.UP*0.18,0.022,0.02,0.44,0x5a341c)
			weapon.rotation=Vector3(1.42,0.0,0.0) if rigged_hand else Vector3(0.45,0.0,0.0)
	elif pkey in ["thief","assassin"]:
		var dag_len:float=0.64+float(wtier)*0.04
		var mesh_dag:=world.prop_model("weapon_dagger",weapon,Vector3.ZERO,dag_len,0.0)
		if mesh_dag:
			mesh_dag.scale.x*=1.25
			mesh_dag.scale.z*=1.25
			mesh_dag.position.y=-dag_len*0.22
			weapon.rotation=Vector3(1.48,0.0,0.0) if rigged_hand else Vector3(1.14,0.0,0.0)
			tip_y=dag_len*0.72
		else:
			world.cylinder(weapon,Vector3.UP*0.24,0.025,0.006,0.52,0x8ea6c8,wtier>=3)
			weapon.rotation=Vector3(1.48,0.0,0.0) if rigged_hand else Vector3(1.14,0.0,0.0)
	else:
		var sword_len:float=0.98+float(wtier)*0.07
		var mesh_sword:=world.prop_model("weapon_sword",weapon,Vector3.ZERO,sword_len,0.0)
		if mesh_sword:
			mesh_sword.scale.x*=1.35
			mesh_sword.scale.z*=1.35
			mesh_sword.position.y=-sword_len*0.84
			weapon.rotation=Vector3(-1.35,0.0,0.0) if rigged_hand else Vector3(1.14,0.0,PI)
			tip_y=-sword_len*0.62
		else:
			var length:=0.35+float(wtier)*0.13
			world.cylinder(weapon,Vector3.ZERO,0.029,0.029,0.22,0x4a2e22)
			world.box(weapon,Vector3.UP*0.10,Vector3(0.048,0.043,0.23),0xb57532)
			world.cylinder(weapon,Vector3.UP*0.025-Vector3.UP*0.16,0.05,0.04,0.062,0xe9c879)
			var blade:=world.cylinder(weapon,Vector3.UP*(0.12+length/2),0.055,0.008,length,0x97d9ec if wtier>=3 else 0xb9c8ce,wtier>=3)
			blade.scale.x=0.45
			weapon.rotation=Vector3(-0.62,0.0,PI) if rigged_hand else Vector3(1.14,0.0,0.0)
	# Tier 2-4 enchantment aura glow on upgraded weapons
	if wtier >= 2 and DisplayServer.get_name() != "headless":
		var glow_hex: int = 0xffcf70 if wtier == 2 else (0x6ce8ff if wtier == 3 else (0xc97eff if pkey in ["thief","assassin"] else 0xffd86b))
		var aura := OmniLight3D.new()
		aura.light_color = Color.hex((glow_hex << 8) | 255)
		aura.light_energy = 0.75 + float(wtier - 2) * 0.55
		aura.omni_range = 1.65 + float(wtier - 2) * 0.45
		aura.position = Vector3(0.0, tip_y, 0.0)
		weapon.add_child(aura)
		if wtier >= 3:
			var mote := SphereMesh.new()
			mote.radius = 0.032 + float(wtier - 3) * 0.014
			mote.height = mote.radius * 2.0
			world.part(weapon, mote, Vector3(0.0, tip_y, 0.0), glow_hex, true)

func _process(delta: float):
	if is_instance_valid(codex_spin):
		codex_spin.rotation.y+=delta*0.85
	if cam_shake > 0.001:
		cam_shake = maxf(0.0, cam_shake - delta * 4.8)
		camera.h_offset = randf_range(-1.0, 1.0) * cam_shake
		camera.v_offset = randf_range(-1.0, 1.0) * cam_shake
	elif camera.h_offset != 0.0 or camera.v_offset != 0.0:
		camera.h_offset = 0.0
		camera.v_offset = 0.0

func shake_cam(amount: float = 0.075):
	if quick or testing: return
	cam_shake = maxf(cam_shake, amount)

func popup(world_pos: Vector3, text: String, tint: Color = GOLD, big := false):
	if testing or quick or DisplayServer.get_name() == "headless": return
	if not is_instance_valid(camera) or camera.is_position_behind(world_pos): return
	var pt := camera.unproject_position(world_pos)
	var l := Label.new()
	l.text = text
	l.add_theme_font_override("font", serif)
	l.add_theme_font_size_override("font_size", 30 if big else 22)
	l.add_theme_color_override("font_color", tint)
	l.add_theme_constant_override("outline_size", 6 if big else 4)
	l.add_theme_color_override("font_outline_color", Color("080d16f2"))
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	l.size = Vector2(280, 44)
	l.position = Vector2(clampf(pt.x - 140.0, 20.0, 980.0), clampf(pt.y - 24.0, 70.0, 510.0))
	l.z_index = 20
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(l)
	var tw := l.create_tween().set_parallel(true)
	tw.tween_property(l, "position:y", l.position.y - (68.0 if big else 48.0), 0.92).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
	tw.tween_property(l, "modulate:a", 0.0, 0.42).set_delay(0.50)
	tw.chain().tween_callback(l.queue_free)

func sync_extra_foes():
	var want: int = clampi(int(state.get("foe_count", 1)) - 1, 0, 3) if state.get("foe") else 0
	# Fell extra flankers smoothly when count drops (Cleave / pack attrition!)
	while extra_foes.size() > want:
		var fallen: Node3D = extra_foes.pop_back()
		if is_instance_valid(fallen):
			animate(fallen, "Defeat", false)
			var tw := fallen.create_tween().set_parallel(true)
			tw.tween_property(fallen, "position:y", -0.35, 0.36)
			tw.tween_property(fallen, "scale", Vector3.ONE * 0.05, 0.36)
			tw.chain().tween_callback(fallen.queue_free)
	if not state.get("foe"): return
	var side: Vector3 = facing.cross(Vector3.UP)
	while extra_foes.size() < want:
		var idx := extra_foes.size()
		var flank := world.creature(int(state.foe.kind), int(state.foe.level))
		shade(flank)
		var lr: float = 1.0 if idx % 2 == 0 else -1.0
		var row_push: float = 1.26 + float(int(idx / 2)) * 0.34
		flank.position = focus + facing * row_push + side * (lr * 0.86)
		flank.look_at(focus - facing * 0.6, Vector3.UP, true)
		animate(flank, "Idle", true)
		if flank.has_meta("player"):
			(flank.get_meta("player") as AnimationPlayer).advance(0.45 * (idx + 1))
		extra_foes.append(flank)

func fire_arc(cold := false):
	var bolt:=world.anchor(hero.position+Vector3.UP*0.92+facing*0.42)
	for i in 11:
		var ember:=SphereMesh.new()
		ember.radius=.127-i*.009
		ember.height=ember.radius*2
		var c_head:int = 0x7ef2ff if cold else 0xff9523
		var c_tail:int = 0x1c78c8 if cold else 0xec3812
		world.part(bolt,ember,Vector3.UP*sin(i*2.0)*.05-facing*i*.043,c_head if i<3 else c_tail,true)
	var path:=create_tween()
	path.tween_property(bolt,"position",enemy.position+Vector3.UP*0.82,0.22)
	path.parallel().tween_property(bolt,"rotation:y",0.28,0.22)
	path.tween_property(bolt,"scale",Vector3.ZERO,0.10)
	path.tween_callback(bolt.queue_free)

func radiant_burst(hex_rgb: int = 0xffe082):
	var halo:=world.anchor(hero.position+Vector3.UP*0.95)
	var light:=OmniLight3D.new()
	light.light_color=Color.hex((hex_rgb<<8)|255)
	light.light_energy=3.0
	light.omni_range=2.6
	halo.add_child(light)
	var ring_m:=TorusMesh.new()
	ring_m.inner_radius=0.22
	ring_m.outer_radius=0.28
	var ring:=world.part(halo,ring_m,Vector3.ZERO,hex_rgb,true)
	var tw:=create_tween().set_parallel(true)
	tw.tween_property(ring,"scale",Vector3(2.8,1.0,2.8),0.38).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
	tw.tween_property(ring,"position:y",0.65,0.38)
	tw.tween_property(light,"light_energy",0.0,0.38)
	tw.chain().tween_callback(halo.queue_free)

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
	b.set_meta("label",title)
	b.set_meta("special",special)
	b.text = "   "+title
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.add_theme_font_override("font",serif)
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(122,44)
	if state.get("menu")=="Shop":
		b.custom_minimum_size = Vector2(122,36)
		b.add_theme_font_size_override("font_size",15)
	elif overlay in ["Maneuvers","Conviction","Parley"]:
		b.custom_minimum_size = Vector2(122,40)
	if state.get("menu")=="Shop" or overlay in ["Maneuvers","Conviction","Parley"]:b.clip_text=true
	b.add_theme_font_size_override("font_size",18 if large else 17)
	b.add_theme_color_override("font_color",GOLD if special else PALE)
	for mode in ["normal","hover","pressed"]:
		var style := StyleBoxFlat.new()
		style.bg_color = Color("1f2e36") if mode=="normal" else Color("4a3f32")
		style.border_color = GOLD if special else Color("6f5c41")
		style.set_border_width_all(1)
		style.set_corner_radius_all(8)
		style.shadow_size=3
		style.shadow_color=Color(0,0,0,.33)
		style.content_margin_left = 12
		style.content_margin_right = 10
		b.add_theme_stylebox_override(mode,style)
	b.pressed.connect(command.bind(cmd))
	b.mouse_entered.connect(func():
		var idx:=key_buttons.find(b)
		if idx>=0 and idx!=selection:
			selection=idx
			highlight()
	)
	b.size_flags_horizontal=Control.SIZE_EXPAND_FILL
	parent.add_child(b)
	keys.append(cmd)
	key_buttons.append(b)

func option(title: String,cmd: String,special := false):
	control(title,cmd,grid,special)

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
	label("Complete True20 Edition     •     v3.0" if overlay=="Roster" else ("D-pad Move   A Choose   B Back" if input_style=="controller" else "Arrows/WASD Move   •   Enter/E Pick   •   L-Shift More Info   •   Esc Back"),Vector2(menu_x,628),menu_width,14,accent)

func sync_ui():
	set_view()
	codex_spin=null
	info_panel=null
	info_open=false
	for child in ui.get_children():
		ui.remove_child(child)
		child.queue_free()
	keys.clear()
	key_buttons.clear()
	selection=0
	edit=null
	if (not state.is_empty() and state.menu!="" and state.menu!="Lamp" or overlay in ["Pip","Gossip","Rumor","Crier","Origins","Gifts","Review","Sheet","Skills","Kit","Codex","Residents","Powers"]):
		panel(Vector2.ZERO,Vector2(1280,720),Color("07121cd9"))
	story=label("",Vector2(40,565),1200,21,PALE,HORIZONTAL_ALIGNMENT_CENTER)
	if overlay in ["Origins","Gifts","Review"]:
		origins()
	elif overlay=="Skills":
		skill_page()
	elif overlay=="Kit":
		kit_page()
	elif overlay=="Codex":
		codex_page()
	elif overlay=="Residents":
		residents_page()
	elif overlay=="Powers":
		powers_page()
	elif overlay=="Maneuvers":
		maneuvers_page()
	elif overlay=="Conviction":
		conviction_page()
	elif overlay=="Parley":
		parley_page()
	elif overlay=="Keys":
		draw_bindings()
	elif overlay=="Ledger":
		ledger()
	elif overlay=="Pip":
		small_scene("Pip, still employed","Thou didst save my neck! I would bow, but it hath the day off.")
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
		sheet("Twenty Below","Twenty bells fell down the well.\nOne hero. One long rope. Verily, what could go wrong?",true,254,1)
		for i in 3:
			option(saves[i] if saves[i] else "New hero   /   Slot "+str(i+1),"slot"+str(i),saves[i]!="")
		option("Guide & settings","help")
		option("Flee to Windows","quit")
	elif overlay=="Replace":
		sheet("Hero "+str(slot),saves[slot-1],true,233,1)
		if saves[slot-1]!="Unreadable save":
			option("Continue","load "+str(slot),true)
		option("Make new hero","create")
		option("Back","roster")
	elif overlay=="Create":
		sheet("I     Pick thy Path","Race: %s  •  11 True20 Paths: Warrior, Adept & Expert."%BG_NAMES[bg_idx],true,276,3)
		edit=LineEdit.new()
		edit.max_length=16
		edit.placeholder_text="Thy name"
		edit.position=Vector2(menu_x,214)
		edit.size=Vector2(menu_width,44)
		edit.add_theme_font_size_override("font_size",20)
		edit.text=nickname
		edit.text_changed.connect(func(s): nickname=s)
		edit.text_submitted.connect(func(_s): edit.release_focus())
		edit.z_index=4
		ui.add_child(edit)
		for i in PATH_LIST.size():
			var pid:String=PATH_LIST[i]
			option(("✓ " if pid==path_id else "")+PATH_NAMES[i],pid,pid==path_id)
		option("Ironbell: "+("ON" if ironbell_mode else "OFF"),"toggle_ironbell",ironbell_mode)
		option("Race: "+BG_NAMES[bg_idx]+" ›","nextbg")
		option("Next look ›","nextlook")
		option("Abilities ›","origins",true)
		option("Back","roster")
		label(PATH_DESC.get(path_id,""),Vector2(menu_x,566),menu_width,14,GOLD)
		var psh:Dictionary=preview_for_path(path_id)
		if not psh.is_empty():
			var flist:PackedStringArray=[]
			for f in psh.get("feats",[]):
				if flist.size()<4:flist.append(str(f.name))
			label("Starting Feats: "+", ".join(flist)+"   (Press L-Shift for details!)",Vector2(menu_x,588),menu_width,13,COOL)
	elif overlay=="Confirm":
		sheet("Erase this hero?",saves[slot-1]+"\nAlas, this tale will be lost.",true,263)
		option("Keep save","roster")
		option("Erase & replace","start")
	elif overlay=="Mixer":
		sheet("The Minstrels’ Hall","Music    %d%%      /      Effects    %d%%\n\n%s"%[ensemble.music_volume,ensemble.effects_volume,"All sound is muted." if quiet else "Clink some silver to test thy sound."],false,302)
		option("Music  −","less_music")
		option("Music  +","more_music")
		option("Effects  −","less_fx")
		option("Effects  +","more_fx")
		option("Unmute all" if quiet else "Mute all","audio")
		option("Test coins","hear")
		option("Back","backui")
	elif overlay=="Help":
		sheet("Ye Olde Field Guide","Move: WASD, Arrows, or 8 4 2 6.  Use: E, Enter, 5.  Map: Tab.\nClick sides to turn, top to step, bottom to back up.\n\nFight: 1–5.  Flee: 3 or 7.  Hero: I.  Bandage: H.  Motion: M.\nPad: D-pad moves, A picks, B backs out, X maps, Y shows hero.\n\nTalent: F.  Look: L.  Wait: V.  Notes: J.\nBeat the warden, grab the bell, go to the Shrine. Auto-saved!",false,467)
		option("Smooth steps" if quick else "Instant steps","motion")
		option("Music & sound","mixer")
		option("Normal print" if large else "Big print","scale")
		option("Hide cues" if subtitles else "Show cues","captions")
		option("Extra keys","keys")
		option("Back","backui",true)
	elif overlay=="Pause":
		sheet("By the light of the well","Slot %d    /    %s    /    %s"%[slot,state.name,date_text()])
		option("Resume","backui",true)
		option("Guide & settings","help")
		option("Pick hero","roster")
		option("Flee to Windows","quit")
	elif overlay=="Depths":
		depths()
	elif overlay=="Map":
		draw_map()
	elif overlay=="Sheet":
		draw_sheet()
	elif overlay=="Log":
		var lines:Array=[]
		for r in state.sheet.get("rolls",[]).slice(0,7):
			lines.append("%s: d20(%d)%+d = %d vs %d • %s  (%s)"%[r.label,int(r.die),int(r.modifier),int(r.total),int(r.dc),r.outcome,r.breakdown])
		if lines.is_empty():lines=state.log.slice(-6)
		sheet("True20 Roll Ledger","\n".join(lines),false,558)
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
		var b:Button=key_buttons[i]
		var raw:String=str(b.get_meta("label",b.text))
		var sp:bool=bool(b.get_meta("special",false))
		if i==selection:
			b.text="▸  "+raw
			b.add_theme_color_override("font_color",GOLD)
			var st:=StyleBoxFlat.new()
			st.bg_color=Color("294847")
			st.border_color=GOLD
			st.set_border_width_all(2)
			st.set_corner_radius_all(8)
			st.shadow_size=4
			st.shadow_color=Color(0,0,0,.45)
			st.content_margin_left=10
			st.content_margin_right=10
			b.add_theme_stylebox_override("normal",st)
			b.self_modulate=Color.WHITE
		else:
			b.text="   "+raw
			b.add_theme_color_override("font_color",GOLD if sp else PALE)
			var st:=StyleBoxFlat.new()
			st.bg_color=Color("1f2e36")
			st.border_color=Color("8c724c") if sp else Color("584a37")
			st.set_border_width_all(1)
			st.set_corner_radius_all(8)
			st.shadow_size=2
			st.shadow_color=Color(0,0,0,.28)
			st.content_margin_left=10
			st.content_margin_right=10
			b.add_theme_stylebox_override("normal",st)
			b.self_modulate=Color.WHITE
	if info_open:render_more_info()

func d20_chance(bonus:int,dc:int)->int:
	return clampi(21-(dc-bonus),0,20)*5

func attack_chance(atk:int,def:int)->int:
	return clampi(21-(def-atk),1,19)*5

func preview_for_path(pid:String)->Dictionary:
	var key:String="%s|%s"%[pid,draft_csv()]
	if preview_cache.has(key):return preview_cache[key]
	var res:=exchange("preview %s %s"%[pid,draft_csv()])
	if res.has("sheet"):
		preview_cache[key]=res.sheet
		return res.sheet
	return {}

func skill_entry(sname:String)->Dictionary:
	if state.is_empty() or not state.has("sheet"):return {}
	for sk in state.sheet.get("skills",[]):
		if str(sk.get("id","")).to_lower()==sname.to_lower() or str(sk.get("name","")).to_lower()==sname.to_lower():
			return sk
	return {}

func more_info_for(idx:int)->Dictionary:
	if idx<0 or idx>=keys.size():return {}
	var cmd:String=str(keys[idx])
	var b:Button=key_buttons[idx]
	var raw_label:String=str(b.get_meta("label",cmd))
	var explicit:String=str(b.get_meta("info",""))
	if explicit!="":
		return {"title":raw_label,"body":explicit}
	# Character Creation: 11 Role-Paths
	if cmd in PATH_LIST:
		var psh:Dictionary=preview_for_path(cmd)
		if not psh.is_empty():
			var lines:PackedStringArray=[]
			lines.append("%s  (%s)  •  Core: %s"%[psh.path_name,psh.role,psh.core_ability])
			lines.append(str(psh.get("core_desc","")))
			lines.append("\nStarting Feats & Powers:")
			for f in psh.get("feats",[]):
				lines.append("• %s: %s"%[f.name,f.summary])
			var sks:PackedStringArray=[]
			for sk in psh.get("skills",[]):
				if int(sk.get("ranks",0))>0:sks.append(str(sk.name))
			lines.append("\nTrained Skills: "+", ".join(sks))
			if psh.get("gear",[]).size()>0:
				lines.append("Starting Weapon: %s"%str(psh.gear[0].name))
			return {"title":str(psh.path_name)+" — Path Guide","body":"\n".join(lines)}
	if cmd=="nextbg":
		var psh:Dictionary=preview_for_path(path_id)
		return {"title":"Race: "+BG_NAMES[bg_idx],"body":str(psh.get("background_traits","Choose thy hero's people."))+"\n\nClick or press Enter to cycle through all 6 True20 races."}
	if cmd=="toggle_ironbell":
		return {"title":"Ironbell Mode","body":"A tougher quest for brave delvers!\n\n• Every floor is +1 colder.\n• Conviction Rewind is turned OFF.\n• Earn an Ironbell badge if thou dost ring all 20 bells."}
	if cmd.begins_with("gift"):
		var gi:=int(cmd.substr(4))
		var gdesc:=[
			"Dodge Focus: +1 Defense all the time. Harder for foes to hit thee!",
			"Wealthy: +4 Wealth score. Higher daily bank interest and richer payouts.",
			"Great Fortitude: +2 Fortitude saves. Helps resist poison, cold & ghoul claws.",
			"Iron Will: +2 Will saves. Helps resist mind tricks & Adept casting fatigue!",
			"Lightning Reflexes: +2 Reflex saves. Helps dodge traps & dragon breath.",
			"Connected: +2 Diplomacy & Gather Info in Hearthcross town."
		]
		return {"title":START_FEATS[clampi(gi,0,gdesc.size()-1)],"body":gdesc[clampi(gi,0,gdesc.size()-1)]+"\n\nHuman heroes get this bonus feat at Level 1!"}
	if cmd.begins_with("study"):
		var si:=int(cmd.substr(5))
		var sdesc:=[
			"Survival (WIS): Brave the bitter cold, track foes, and calm beasts.",
			"Search (INT): Spot glass traps, hidden chests, and secret nooks.",
			"Sense Motive (WIS): Size up foes in battle, spot Doubles & catch scams.",
			"Diplomacy (CHA): Talk past intelligent foes and win over townsfolk.",
			"Medicine (WIS): Treat wounds, frostbite, and injured scouts.",
			"Stealth (DEX): Sneak past patrols and open fights with Sneak Attack!"
		]
		return {"title":START_SKILLS[clampi(si,0,sdesc.size()-1)],"body":sdesc[clampi(si,0,sdesc.size()-1)]+"\n\nGrants full trained ranks (Level + 3) in this skill!"}
	if cmd in ["next_virtue","next_vice"]:
		return {"title":"Thy True20 Nature","body":"Following thy Virtue or Vice in encounters restores +1 Conviction!\n\nVirtue: %s\nVice: %s"%[VIRTUE_NAMES[virtue_idx],VICE_NAMES[vice_idx]]}
	# Combat & Tactics live odds!
	var f:Dictionary=state.get("foe",{}) if state.get("foe") is Dictionary else {}
	var atk:int=int(state.get("attack",0))
	var fdef:int=int(f.get("defense",12))
	var flv:int=int(f.get("level",1))
	var fwill:int=int(f.get("will",0))
	if cmd=="attack" and not f.is_empty():
		var pct:=attack_chance(atk,fdef)
		return {"title":"Strike","body":"Swing thy weapon at %s!\n\nThy Attack: %+d vs Defense %d  →  %d%% chance to hit.\n(Nat 20 always hits; Nat 1 always misses.)"%[f.get("name","foe"),atk,fdef,pct]}
	if cmd=="power_attack" and not f.is_empty():
		var pct:=attack_chance(atk-2,fdef)
		return {"title":"Power Attack (True20 1-for-1)","body":"Trade Attack accuracy for extra Damage (1-for-1; scales up to -5/+5 with Power Attack feat).\n\nEstimated hit chance: ~%d%% vs Defense %d."%[pct,fdef]}
	if cmd=="defensive" and not f.is_empty():
		var pct:=attack_chance(atk-2,fdef)
		return {"title":"Defensive Attack (-2 Atk / +2 Def)","body":"Fight cautiously! Take -2 Attack to gain +2 Defense this round.\n\nHit chance: %d%% vs Defense %d."%[pct,fdef]}
	if cmd=="all_out" and not f.is_empty():
		var pct:=attack_chance(atk+2,fdef)
		return {"title":"All-Out Attack (+2 Atk / -2 Def)","body":"Throw caution to the wind! Gain +2 Attack (+3 with feat) for -2 Defense this round.\n\nHit chance: %d%% vs Defense %d."%[pct,fdef]}
	if cmd=="accurate" and not f.is_empty():
		var pct:=attack_chance(atk+2,fdef)
		return {"title":"Accurate Attack (+2 Atk / -2 Dmg)","body":"Aim for a gap in armor! Gain +2 Attack (+3 with feat) for -2 Damage this round.\n\nHit chance: %d%% vs Defense %d."%[pct,fdef]}
	if cmd=="guard" and not f.is_empty():
		var pct:=attack_chance(atk-3,fdef)
		return {"title":"Guard (+4/+6/+8 Defense)","body":"Brace behind thy guard! +4 Defense (+6/+8 with Improved Defense) and blocks foe specials.\n\nCounter-jab hit chance: %d%%."%[pct]}
	if cmd=="maneuver feint" and not f.is_empty():
		var sk:=skill_entry("bluff")
		var bon:int=int(sk.get("total",0))
		var dc:int=10+int(flv/2)+maxi(fwill,0)
		var tr:String="Trained" if int(sk.get("ranks",0))>0 else "Untrained"
		return {"title":"Feint (Bluff)","body":"Trick the foe to make them Flat-footed on thy next hit (enables Sneak Attack!).\n\nBluff (%s): %+d vs DC %d  →  %d%% chance."%[tr,bon,dc,d20_chance(bon,dc)]}
	if cmd=="maneuver demoralize" and not f.is_empty():
		var sk:=skill_entry("intimidate")
		var bon:int=int(sk.get("total",0))
		var dc:int=10+int(flv/2)+maxi(fwill,0)
		var tr:String="Trained" if int(sk.get("ranks",0))>0 else "Untrained"
		return {"title":"Demoralize (Intimidate)","body":"Rattle the foe! On success, foe is Shaken (-2 Attack & Defense).\n\nIntimidate (%s): %+d vs DC %d  →  %d%% chance."%[tr,bon,dc,d20_chance(bon,dc)]}
	if cmd=="maneuver assess" and not f.is_empty():
		var sk:=skill_entry("sense_motive")
		var bon:int=int(sk.get("total",0))
		var dc:int=10+int(flv/2)
		var tr:String="Trained" if int(sk.get("ranks",0))>0 else "Untrained"
		return {"title":"Assess Foe (Sense Motive)","body":"Study thy foe's weak spots! Reveals exact Fort/Ref/Will Saves in thy Codex and grants +2 Insight on thy next attack.\n\nSense Motive (%s): %+d vs DC %d  →  %d%% chance."%[tr,bon,dc,d20_chance(bon,dc)]}
	if cmd=="maneuver trip" and not f.is_empty():
		var dc:int=10+maxi(int(f.get("attack",0)),int(f.get("fort",0)))
		return {"title":"Trip (Prone & Stunned)","body":"Sweep the foe off its feet! On success, foe falls Prone and skips its hit back.\n\nTarget DC: %d."%dc}
	if cmd=="maneuver pin" and not f.is_empty():
		var pct:=attack_chance(atk,fdef)
		return {"title":"Ranged Pin (Frost-Strider)","body":"Pin the foe's cloak with an arrow! Foe is Flat-footed & Stunned (no hit back).\n\nBow Atk %+d vs Def %d  →  %d%% chance."%[atk,fdef,pct]}
	if cmd=="maneuver fascinate" and not f.is_empty():
		var sk:=skill_entry("perform")
		var bon:int=int(sk.get("total",0))
		var dc:int=10+int(flv/2)+maxi(fwill,0)
		return {"title":"Fascinate (Perform)","body":"Hook the foe with thy song! Foe skips its turn (-2 Defense, +4 to Parley).\n\nPerform: %+d vs DC %d  →  %d%% chance."%[bon,dc,d20_chance(bon,dc)]}
	if cmd.begins_with("parley ") and not f.is_empty():
		var app:=cmd.substr(7)
		var sk_id:String="diplomacy" if app in ["diplomacy","bribe"] else ("survival" if app=="empathy" else app)
		var sk:=skill_entry(sk_id)
		var bon:int=int(sk.get("total",0))+(6 if app=="bribe" else 0)
		var tr:String="Trained" if int(sk.get("ranks",0))>0 else "Untrained"
		var dc:int=15+int(flv/2)
		return {"title":"Parley ("+app.capitalize()+")","body":"Win the fight with words instead of blades! Beat DC by 5+ to shift Attitude two steps and clear the room.\n\nSkill (%s): %+d vs ~DC %d  →  ~%d%% chance."%[tr,bon,dc,d20_chance(bon,dc)]}
	if cmd.begins_with("cast "):
		var pid:=cmd.substr(5)
		for p in state.get("sheet",{}).get("powers",[]):
			if str(p.get("id",""))==pid:
				var will:int=int(state.sheet.get("will",0))
				var fdc:int=int(p.get("fatigue_dc",11))
				var fpct:int=d20_chance(will,fdc) if bool(p.get("fatiguing",true)) else 100
				var aoe:String="Hits ALL standing foes!\n" if bool(p.get("aoe",false)) else ""
				return {"title":str(p.name)+" (Supernatural Power)","body":aoe+"Power Bonus: %+d   •   Save DC: %d\nFatigue Save: Will %+d vs DC %d  →  %d%% chance to stay Fresh."%[int(p.get("bonus",0)),int(state.sheet.get("power_dc",11)),will,fdc,fpct]}
	if cmd=="use" and overlay=="Spring":
		return {"title":"Drink from the Spring","body":"Fountains ALWAYS clear thy Fatigue back to 0!\nOn thy first drink on each floor, the Saint also heals a wound, warms thee to 100%, and gives a special gift."}
	var tip:String=b.tooltip_text
	if tip!="":
		return {"title":raw_label,"body":tip}
	return {"title":raw_label,"body":"Highlight any option and press Enter or E to choose it."}

func close_more_info():
	info_open=false
	if is_instance_valid(info_panel):
		info_panel.queue_free()
	info_panel=null

func toggle_more_info():
	if info_open:
		close_more_info()
		return
	if keys.is_empty():return
	info_open=true
	render_more_info()

func render_more_info():
	if is_instance_valid(info_panel):
		info_panel.queue_free()
		info_panel=null
	var data:Dictionary=more_info_for(selection)
	if data.is_empty():
		info_open=false
		return
	var box:=Control.new()
	box.z_index=35
	box.mouse_filter=Control.MOUSE_FILTER_STOP
	ui.add_child(box)
	info_panel=box
	var px:float=42.0 if menu_x>300 else 650.0
	var py:float=96.0
	var pw:float=540.0
	var ph:float=450.0
	var bg:=Panel.new()
	bg.position=Vector2(px,py)
	bg.size=Vector2(pw,ph)
	var st:=StyleBoxFlat.new()
	st.bg_color=Color("0b1622f5")
	st.border_color=GOLD
	st.set_border_width_all(2)
	st.set_corner_radius_all(10)
	st.shadow_size=12
	st.shadow_color=Color(0,0,0,0.65)
	bg.add_theme_stylebox_override("panel",st)
	box.add_child(bg)
	var tl:=Label.new()
	tl.text=str(data.get("title","More Info"))
	tl.position=Vector2(px+22,py+18)
	tl.size=Vector2(pw-44,34)
	tl.add_theme_font_override("font",serif)
	tl.add_theme_font_size_override("font_size",22)
	tl.add_theme_color_override("font_color",GOLD)
	box.add_child(tl)
	var bl:=Label.new()
	bl.text=str(data.get("body",""))
	bl.position=Vector2(px+22,py+62)
	bl.size=Vector2(pw-44,ph-108)
	bl.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	bl.add_theme_font_override("font",serif)
	bl.add_theme_font_size_override("font_size",17)
	bl.add_theme_color_override("font_color",PALE)
	box.add_child(bl)
	var fl:=Label.new()
	fl.text="Left Shift or Esc: Close   •   Arrows: Inspect other choices"
	fl.position=Vector2(px+22,py+ph-36)
	fl.size=Vector2(pw-44,24)
	fl.add_theme_font_override("font",serif)
	fl.add_theme_font_size_override("font_size",14)
	fl.add_theme_color_override("font_color",COOL)
	box.add_child(fl)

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
const HOST={"I":"Hugh • Innkeeper","A":"Maren • Vault Keeper","P":"Garrick • Smith","H":"Elin • Bell keeper","S":"Ruth • Lift keeper","M":"Hal • Town crier","G":"Captain Bram • Watch","N":"Widow Martha • Row","W":"Frozen Canal","Y":"Vex • Guild Alley","V":"Collector's Stronghouse",".":"Hal • Town crier"}
const SAINT=["Urgency","Joy","Fear","Anger","Sadness","Serenity","Apprehension","Annoyance","Pensiveness","Ecstasy","Terror","Rage","Grief","Dreamer"]
const VERB={"Q":"Read notice","W":"Inspect","N":"Speak / Rest","I":"Lantern Inn","H":"Shrine","A":"Vault","P":"Foundry","S":"The Well","M":"Market Square","G":"Watchpost","Y":"Guild Alley","V":"Inspect","L":"Pull chain","F":"Spring","O":"Keepsake","R":"Mirror","D":"Bell lock","U":"Hearth","B":"Take bell"}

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
	if model.has_meta("player"):
		animate(model,"01_",true)
		(model.get_meta("player") as AnimationPlayer).advance(0.15)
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
	sheet("Ye Olde Keys","Pick a move, then press a spare letter. Esc cancels. Old keys still work." if rebinding=="" else "Press a key for "+CUSTOM[rebinding]+". Esc cancels.",false,232)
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
	var profile=art("portrait",20,15,88,88,Color("55cdb2") if state.condition in ["Sound","Hale"] else Color("ff9b66"))
	profile.figure=face()
	profile.amount=clampf(1.0-state.fatigue*0.18,0.16,1)
	tag_label(state.name,Vector2(119,14),240,22,LIGHT)
	tag_label("Lv %d %s  •  %s"%[state.level,state.sheet.get("path_name","Hero"),state.condition],Vector2(119,44),280,15,COOL)
	var place:String=state.title if state.depth==0 else "%02d    %s"%[state.depth,state.title]
	if not state.foe:
		var compass=art("compass",490,8,300,63)
		compass.caption="?" if state.journey.lost else ["N","E","S","W"][int(state.heading)]
		tag_label(place,Vector2(390,65),500,19,LIGHT,true)
		var context:String=VERB.get(state.tile,"")
		if state.tile=="S" and state.depth>0:context="Use stair"
		if state.tile=="O" and state.hero.finds[int(state.depth)]:context=""
		if state.tile=="B" and state.bells>=state.depth or state.tile=="F" and state.floor.drank or (state.depth>0 and state.tile=="V" and state.floor.cache) or state.tile=="D" and state.floor.riddle:context=""
		aim(0,108,315,484,"left",48,329)
		aim(965,108,315,484,"right",1188,329)
		aim(315,106,650,168,"forward",618,178)
		aim(315,274,650,198,"use" if context else "forward",618,351)
		aim(315,472,650,130,"back",618,492)
		if context:
			art("frame",506,630,268,61)
			var hint:String={"pad":"5","controller":"A","mouse":"◆"}.get(input_style,"E")
			tag_label(hint+"     "+context,Vector2(509,642),262,20,LIGHT,true)
			touch(Vector2(506,630),Vector2(268,61),"use","Use")
		var recent_rolls:Array=state.sheet.get("rolls",[])
		if not recent_rolls.is_empty():
			var lr:Dictionary=recent_rolls[0]
			var rtxt:String="%s: d20(%d)%+d=%d vs %d • %s"%[lr.label,int(lr.die),int(lr.modifier),int(lr.total),int(lr.dc),lr.outcome]
			if show_roll_detail and lr.get("breakdown","")!="":
				rtxt+="  [%s]"%lr.breakdown
			tag_label(rtxt,Vector2(305,598),670,14,Color("9ce2be") if lr.success else Color("ffb089"),true)
			touch(Vector2(340,594),Vector2(600,26),"toggle_roll_detail","Click to show or hide roll math",true)
		if minimap_on and not state.journey.lost:
			draw_minimap()
		if state.depth>0:
			if state.journey.omen or state.journey.guard:
				tag_label("Foe Exposed" if state.journey.omen else "Braced",Vector2(26,103),210,17,GOLD)
			var chill:String="%d°F   •   "%state.extra.temp+("Safe" if state.extra.next==0 else "Cold check in %d min"%state.extra.next)
			tag_label(chill,Vector2(952,611),299,16,COOL,true)
		else:
			var hr:=int(state.minutes/60.0)%24
			var thr:int=int(state.sheet.get("town_threat",6))
			var peace:bool=bool(state.sheet.get("town_peace",false))
			var time_tag:String="Day %d • %02d:%02d%s • %s"%[int(state.minutes/1440.0)+1,hr,int(state.minutes)%60," (Night)" if hr<6 or hr>=20 else "","Safe Curfew" if peace else "Threat %d"%thr]
			tag_label(time_tag,Vector2(890,611),370,14,Color("9ce2be") if peace else GOLD,true)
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
		touch(Vector2(15,646),Vector2(338,58),"journal","Warmth, food, water, silver")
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

func draw_minimap():
	var rows:Array=state.get("map",[])
	if rows.is_empty():return
	var h:int=rows.size()
	var w:int=rows[0].length()
	var cell:int=10 if h<=13 else 8
	var bw:int=w*cell+16
	var bh:int=h*cell+24
	var ox:int=1280-bw-18
	var oy:int=86
	panel(Vector2(ox,oy),Vector2(bw,bh),Color("09141fcc"))
	label("M I N I M A P   [N]",Vector2(ox+6,oy+1),bw-12,11,GOLD,HORIZONTAL_ALIGNMENT_CENTER)
	touch(Vector2(ox,oy),Vector2(bw,bh),"toggle_minimap","Hide/show minimap [N]",true)
	for y in h:
		for x in w:
			if state.depth>0 and not state.floor.seen.has([float(x),float(y)]):continue
			var m:String=rows[y][x]
			if m=="#":continue
			var col:=Color("5f7488aa")
			if x==state.x and y==state.y:col=Color("ffcf5c")
			elif m=="B" and state.bells<state.depth:col=Color("ffe484")
			elif m=="K" and not state.floor.cleared:col=Color("e8544c")
			elif m in ["U","F","I","H"]:col=Color("66d4b8")
			elif m in ["S","L","P","A","G","Y","V","N","W"]:col=Color("9ec5e6")
			panel(Vector2(ox+8+x*cell,oy+19+y*cell),Vector2(cell-1,cell-1),col)

func duel_hud():
	var fc:int=int(state.get("foe_count",1))
	var bphase:int=int(state.get("boss_phase",0))
	var foe_head:String="%s   ·   Lv %d"%[state.foe.name,state.foe.level]+("   ★ PHASE %d"%bphase if bphase>=2 else "")+("   (%d foes)"%fc if fc>1 else "")
	tag_label(foe_head,Vector2(220,12),840,24,Color("ffda78") if bphase>=2 else LIGHT,true)
	var wounds:Dictionary=state.foe.track
	var line:="Defense %d  •  %d hurt  •  %d wounds  •  %s"%[state.foe.defense,wounds.hurt,wounds.wounds,String(state.foe.get("attitude","hostile")).capitalize()]
	if state.foe.get("flat_footed",false):line+="  •  Flat-Footed"
	if state.foe.get("shaken",false):line+="  •  Shaken"
	if state.foe.get("fascinated",false):line+="  •  Fascinated"
	var init_info:Dictionary=state.get("initiative",{})
	if int(state.foe.rounds)==0 and init_info.get("note","")!="":
		var surp:String=String(init_info.get("surprise","none"))
		var scol:Color=Color("7df2b8") if surp=="hero" else (Color("ff8468") if surp=="foe" else COOL)
		tag_label("⚔  "+String(init_info.note),Vector2(260,80),760,15,scol,true)
	elif int(state.foe.rounds)%3==2:
		var threats:=["Cutpurse","Cutpurse","Crush","Cutpurse","Charm Song","Heals! (Use fire)","Crush","Dread","Paralyze","Big Crush","Crush","Crush","Mind Gaze","Frostfire","Frost Breath","Gnaw","Crush","Dread","Venom","Alley Ambush","Alley Ambush","Watch Halt","Dread"]
		var kidx:int=clampi(int(state.foe.kind),0,threats.size()-1)
		var warn:String="Crown-Bell Toll!" if (int(state.foe.kind)==0 and int(state.foe.level)==20) else threats[kidx]+"!"
		tag_label("⚠  "+warn+"  Guard now!",Vector2(300,80),680,16,Color("ff9e68"),true)
	tag_label(line,Vector2(240,46),800,16,GOLD,true)
	art("rail",490,104,300,18)
	var strain:int=int(state.sheet.get("strain",0))
	var status_extra:String=""
	if int(state.sheet.get("raging",0))>0:status_extra+="  •  RAGE(%d)"%int(state.sheet.raging)
	if int(state.sheet.get("inspire",0))>0:status_extra+="  •  INSPIRE(+%d)"%int(state.sheet.inspire)
	if bool(state.sheet.get("smite",false)):status_extra+="  •  SMITE"
	tag_label("Fatigue %d/4  •  Strain +%d  •  Conv %d  •  Heat %d%s"%[state.fatigue,strain,state.conviction,state.heat,status_extra],Vector2(22,98),560,14,LIGHT)
	if fc>1:
		var flist:Array=state.get("foes_list",[])
		var fl_txt:String="Pack: "
		for fi in flist.size():
			var fe:Dictionary=flist[fi]
			fl_txt+=("[★%s]" if fe.active else " %s")%fe.name
		tag_label(fl_txt+"  (Tab switch)",Vector2(760,98),500,13,GOLD,false)
	var recent_rolls:Array=state.sheet.get("rolls",[])
	if not recent_rolls.is_empty():
		var lr:Dictionary=recent_rolls[0]
		var rtxt:String="%s: d20(%d)%+d=%d vs %d • %s"%[lr.label,int(lr.die),int(lr.modifier),int(lr.total),int(lr.dc),lr.outcome]
		if show_roll_detail and lr.get("breakdown","")!="":
			rtxt+="  [%s]"%lr.breakdown
		tag_label(rtxt,Vector2(180,524),920,14,Color("9ce2be") if lr.success else Color("ffb089"),true)
		touch(Vector2(260,520),Vector2(760,24),"toggle_roll_detail","Click to show or hide roll math",true)
	var quip:String=state.msg
	if state.msg.begins_with("The warden") or state.msg.begins_with("Boots on") or state.msg.begins_with("An outcast") or state.msg.begins_with("Echoing"):
		var quips:=["He hath sharp claws and a fine opinion of himself.","Thy purse hath caught his eye.","His knuckles have met many a nose.","His beard is older than thy town.","She knows a song that makes teeth itch.","He grows back. Fire stops that.","He hath mistaken thee for lunch.","Thou lookest oddly familiar.","He sniffs. Thou smellest alive.","Mind the horns. Never Flat-footed.","His left boot is a former inn.","Thou art the size of his breakfast.","She begs thee to stay for a bite.","The fire here eats warmth.","Ye olde dragon. Ye tiny hero.","It smelleth thy lunch.","That howl needs no reply.","All bones. No manners.","Eight feet. Not a single boot.","'Half thy silver, delver!'","A big stick swings from the fog.","'Halt in the name of the Watch!'","'Let the twenty bells ring forever!'"]
		quip=quips[clampi(int(state.foe.kind),0,quips.size()-1)]
		if int(state.foe.kind)==0 and int(state.foe.level)==20:quip="The crowned little king bows. At last, a guest."
	if (state.msg.begins_with("Thou ") or state.msg.begins_with("You ")) and state.msg.contains("/"):
		quip=state.msg.get_slice("/",0).strip_edges()
		if state.msg.contains("Stunned"):quip+="    •    Stunned!"
		elif state.msg.contains("Foe hits"):quip+="    •    A hit on thee!"
		elif state.msg.contains("Foe "):quip+="    •    They miss!"
	tag_label(quip,Vector2(40,546),1200,19,LIGHT,true)
	if combat_animating:return
	art("frame",108,582,1064,122,GOLD,0)
	grid=GridContainer.new()
	grid.position=Vector2(126,594)
	grid.size=Vector2(1028,98)
	grid.columns=4
	grid.add_theme_constant_override("h_separation",10)
	grid.add_theme_constant_override("v_separation",8)
	grid.z_index=4
	ui.add_child(grid)
	var path_move_name:String={
		"wizard":"Fire Blast",
		"cleric":"Cure / Power",
		"fighter":"Power Atk",
		"defender":"Power Atk",
		"barbarian":"Rage Cleave",
		"bell_knight":"Smite / Cure",
		"ranger":"Aimed Shot",
		"psion":"Psychic Blast",
		"bard":"Inspire Song",
		"thief":"Feint / Hit",
		"assassin":"Feint / Hit"
	}.get(state.sheet.get("path","fighter"),"Special")
	var btns:Array=[
		["Strike","attack","Hit the foe with thy weapon."],
		[path_move_name,"power","Thy path's special move."],
		["Tactics / Belt","maneuvers","Tricks, powers & items from thy belt."],
		["Guard","guard","Defend (+4/+6 Dodge) & block big hits."],
		["Conviction","conviction_menu","Spend Conviction for big tricks."],
		["Parley","parley_menu","Talk, trick, scare, or bribe the foe."],
		["Target ›" if fc>1 else "Retreat","target_next" if fc>1 else "retreat","Pick next foe [Tab]." if fc>1 else "Step back and flee the fight."]
	]
	for b in btns:
		control(b[0],b[1],grid,b[1]=="power" and state.power)
		key_buttons[-1].tooltip_text=b[2]
	if fc>1:
		control("Retreat","retreat",grid,false)
		key_buttons[-1].tooltip_text="Step back and flee the fight."
	elif state.get("can_rewind",false):
		control("Rewind (1 Conv)","conviction rewind",grid,true)
		key_buttons[-1].tooltip_text="Spend 1 Conviction to undo last turn."
	else:
		control("Sheet / Rolls","journal",grid,false)
		key_buttons[-1].tooltip_text="Check thy stats, rolls & stamps."

func maneuvers_page():
	var sh:Dictionary=state.sheet
	var pkey:String=sh.get("path","fighter")
	var belt:Dictionary=sh.get("consumables",{})
	sheet("Tactics & Belt","Tricks, powers & items from thy belt.",true,202,2)
	if pkey=="barbarian":option("Rage! (Fury)","rage",true)
	elif pkey=="bell_knight":option("Smite Opponent","smite",true)
	elif pkey=="bard":
		option("Inspire Song (+Atk/Dmg)","inspire",true)
		option("Fascinate (Perform)","maneuver fascinate",true)
	elif pkey=="ranger":option("Ranged Pin (Stun)","maneuver pin",true)
	option("Power Atk (−Atk/+Dmg)","power_attack",true)
	option("Defensive (−2/+2 Def)","defensive")
	option("All-Out (+2/−2 Def)","all_out")
	option("Accurate (+2/−2 Dmg)","accurate")
	option("Feint (Flat-footed)","maneuver feint")
	option("Demoralize (Shaken)","maneuver demoralize")
	option("Assess Foe (Saves)","maneuver assess")
	option("Trip (Prone)","maneuver trip")
	if int(belt.get("alchemists_fire",0))>0:option("Alchemist's Fire (%d)"%int(belt.alchemists_fire),"use alchemists_fire",true)
	if int(belt.get("warming_draught",0))>0:option("Warming Draught (%d)"%int(belt.warming_draught),"use warming_draught")
	if int(belt.get("antitoxin",0))>0:option("Antitoxin (%d)"%int(belt.antitoxin),"use antitoxin")
	if int(belt.get("smoke_bomb",0))>0:option("Smoke Bomb (%d)"%int(belt.smoke_bomb),"use smoke_bomb")
	var shown_p:=0
	for p in sh.get("powers",[]):
		if p.combat and shown_p<6:
			var aoe_tag:String=" [AoE]" if p.get("aoe",false) else ""
			option("Cast "+p.name+aoe_tag+" (DC %d)"%int(p.fatigue_dc),"cast "+p.id,true)
			shown_p+=1
	option("Back","backui")

func conviction_page():
	var sh:Dictionary=state.sheet
	sheet("Conviction  (%d / %d)"%[state.conviction,sh.conviction],"Core: %s\nNature: %s / %s"%[sh.core_ability,sh.virtue,sh.vice],true,224,1)
	var r:String=sh.role
	if r=="Warrior":
		option("Determination  (Clear Bruised/Hurt)","conviction determination",true)
	elif r=="Adept":
		option("The Talent  (Clear Strain +%d)"%int(sh.strain),"conviction talent",true)
	else:
		option("Expertise: Diplomacy (+4)","conviction expertise diplomacy",true)
		option("Expertise: Disable Device (+4)","conviction expertise disable_device")
		option("Expertise: Stealth (+4)","conviction expertise stealth")
		option("Expertise: Medicine (+4)","conviction expertise medicine")
	option("Improved Roll  (min 11 on d20)","conviction improved")
	option("Extra Effort  (+4 next roll)","conviction surge")
	option("Instant Recovery  (Ease hurt/Fatigue)","conviction recover")
	if state.get("can_rewind",false):
		option("Conviction Rewind  (Undo turn)","conviction rewind",true)
	option("Back","backui")

func parley_page():
	var f:Dictionary=state.foe
	sheet("Parley  •  "+f.name,"Attitude: %s  •  Rep: %+d\nWin a smart foe (or Beast with Wild Empathy) to Friendly."%[String(f.get("attitude","unfriendly")).capitalize(),int(state.sheet.reputation)],true,230,1)
	option("Diplomacy  (Talk it out)","parley diplomacy",true)
	if state.sheet.get("path","")=="ranger":
		option("Wild Empathy  (Calm beast)","parley empathy",true)
	option("Bluff  (Trick foe)","parley bluff")
	option("Intimidate  (Scare foe)","parley intimidate")
	option("Bribe  (%d+ silver)"%(6+int(f.level)),"parley bribe")
	option("Back","backui")

func codex_page():
	var list:Array=state.sheet.get("codex",[])
	if list.is_empty():
		sheet("Bestiary Stamp Book","No stamps yet! Go meet some beasts.",false,480)
		option("Back","journal")
		return
	codex_idx=posmod(codex_idx,list.size())
	var entry:Dictionary=list[codex_idx]
	var lv_list:Array=entry.get("levels",[])
	var base_lv:int=int(entry.get("base_level",1))
	var max_lv:int=int(entry.get("max_level",20))
	if codex_level<base_lv or codex_level>max_lv:
		codex_level=base_lv
	var stat_row:Dictionary={}
	for r in lv_list:
		if int(r.level)==codex_level:
			stat_row=r
			break
	if stat_row.is_empty() and not lv_list.is_empty():
		stat_row=lv_list[0]
		codex_level=int(stat_row.level)
	var stamped_count:int=0
	for item in list:
		if item.get("seen",false):stamped_count+=1
	var seen:bool=bool(entry.get("seen",false))
	var assessed:bool=bool(entry.get("assessed",false))

	# Illustrated Two-Page Parchment Stamp Book Spread
	art("paper",96,28,1088,664,GOLD,0)
	var ink:=Color("3b2419")
	var accent:=Color("6b4226")
	# Center book spine divider
	panel(Vector2(638,54),Vector2(4,515),Color("8c6b4a55"))

	# Header bar
	label("B E S T I A R Y    S T A M P    B O O K     •     %d / %d  S T A M P E D"%[stamped_count,list.size()],Vector2(132,48),1016,15,accent,HORIZONTAL_ALIGNMENT_CENTER)
	art("rail",132,74,1016,16)

	# LEFT PAGE: Stamp Specimen Portrait + Lore
	var page_tag:String="PAGE #%02d / %02d   •   %s"%[codex_idx+1,list.size(),"★ STAMPED" if seen else "MISSING"]
	label(page_tag,Vector2(136,100),476,16,Color("8b5a14") if seen else Color("776759"))
	# Collector's stamp frame
	art("frame",154,132,436,276,GOLD,0)
	if DisplayServer.get_name()!="headless":
		var svc:=SubViewportContainer.new()
		svc.position=Vector2(166,144)
		svc.size=Vector2(412,252)
		svc.stretch=true
		svc.z_index=3
		svc.mouse_filter=Control.MOUSE_FILTER_IGNORE
		ui.add_child(svc)
		var svp:=SubViewport.new()
		svp.size=Vector2i(412,252)
		svp.own_world_3d=true
		svp.render_target_update_mode=SubViewport.UPDATE_ALWAYS
		svc.add_child(svp)
		var stage:=World.new()
		svp.add_child(stage)
		var spin:=Node3D.new()
		stage.add_child(spin)
		var fig:=stage.creature(int(entry.kind),codex_level)
		fig.reparent(spin,false)
		if not seen:
			for mi in fig.find_children("*","MeshInstance3D",true,false):
				var smat:=StandardMaterial3D.new()
				smat.albedo_color=Color("0e1620")
				smat.roughness=1.0
				(mi as MeshInstance3D).material_override=smat
		codex_spin=spin
		var h_est:float=float(fig.get_meta("height",1.75))
		var cam3:=Camera3D.new()
		stage.add_child(cam3)
		cam3.fov=36.0
		cam3.position=Vector3(0.0,h_est*0.58,maxf(2.1,h_est*1.65))
		cam3.look_at(Vector3(0.0,h_est*0.5,0.0),Vector3.UP)
		cam3.current=true
		var key_l:=DirectionalLight3D.new()
		key_l.rotation=Vector3(-0.38,-0.5,0)
		key_l.light_energy=1.35
		stage.add_child(key_l)
		var fill_l:=DirectionalLight3D.new()
		fill_l.rotation=Vector3(-0.2,2.4,0)
		fill_l.light_energy=0.55
		fill_l.light_color=Color("bcd8ff")
		stage.add_child(fill_l)
		var bg_env:=Environment.new()
		bg_env.background_mode=Environment.BG_COLOR
		bg_env.background_color=Color("15202b") if seen else Color("0d131a")
		bg_env.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
		bg_env.ambient_light_color=Color("d7e2f0")
		bg_env.ambient_light_energy=0.72
		cam3.environment=bg_env
	var realm_str:String="In Hearthcross" if entry.get("urban",false) else "Down the Well"
	var mind_str:String="Smart (Can parley)" if entry.get("intelligent",false) else "Beast / Wild"
	label("%s   •   %s"%[realm_str,mind_str],Vector2(136,422),476,16,accent)
	var lore_lbl:=label(String(entry.lore) if seen else "Not met yet! Meet this foe—or Gather Info—to earn its stamp.",Vector2(136,456),476,17,ink)
	lore_lbl.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART

	# RIGHT PAGE: Species Title, Level Stats Toggle & True20 Ledger
	var display_title:String=String(stat_row.get("title",entry.name)) if seen else "???  (No Stamp Yet)"
	label(display_title,Vector2(666,98),480,30,ink)
	var lv_sub:String="Level %d   (Lv %d – %d)"%[codex_level,base_lv,max_lv] if seen else "Base Lv %d   •   Meet this foe to see stats"%base_lv
	label(lv_sub,Vector2(666,142),480,16,accent)
	art("rail",666,172,470,12)

	if seen and not stat_row.is_empty():
		var fort_s:String="%+d"%int(stat_row.fort) if assessed else "? (Assess)"
		var ref_s:String="%+d"%int(stat_row.reflex) if assessed else "? (Assess)"
		var will_s:String="%+d"%int(stat_row.will) if assessed else "? (Assess)"
		label("Attack Bonus:   %+d"%int(stat_row.attack),Vector2(666,196),235,20,ink)
		label("Defense:   %d"%int(stat_row.defense),Vector2(906,196),235,20,ink)
		label("Toughness:   %+d"%int(stat_row.toughness),Vector2(666,232),235,20,ink)
		label("Damage:   +%d"%int(stat_row.damage),Vector2(906,232),235,20,ink)
		label("Fortitude:   "+fort_s,Vector2(666,276),235,18,accent)
		label("Reflex:   "+ref_s,Vector2(906,276),235,18,accent)
		label("Will Save:   "+will_s,Vector2(666,308),235,18,accent)
		label("Attitude:   "+String(entry.get("attitude","Hostile")),Vector2(906,308),235,18,accent)
		var tr_lbl:=label("Special Trick:   "+String(entry.trait),Vector2(666,352),470,19,Color("7a3519"))
		tr_lbl.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		if int(entry.kind)==0 and codex_level==20:
			label("★ Crowned King (Lv 20 Boss)",Vector2(666,390),470,16,Color("8b5a14"))
		elif not assessed:
			label("Tip: Use Tactics → Assess Foe to learn Saves.",Vector2(666,390),470,15,accent)
	else:
		var unk:=label("Stats stay hid till thou dost meet this foe.\n\nUse ← Prev, Next →, or Next Stamped to flip pages.",Vector2(666,210),470,18,ink)
		unk.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART

	# 23-Stamp Progress Strip
	var strip_str:=""
	for i in list.size():
		if i==codex_idx:strip_str+="[★]" if list[i].get("seen",false) else "[◇]"
		else:strip_str+="◆ " if list[i].get("seen",false) else "· "
	label("Stamps:  "+strip_str,Vector2(666,464),480,15,accent)

	# Bottom Dragon Quest / FF Stamp Book Control Bar
	grid=GridContainer.new()
	grid.position=Vector2(132,576)
	grid.size=Vector2(1016,52)
	grid.columns=6
	grid.add_theme_constant_override("h_separation",8)
	grid.z_index=4
	ui.add_child(grid)
	option("← Prev","codex_prev")
	option("Next →","codex_next")
	option("− Level","codex_lv_down")
	option("+ Level","codex_lv_up",true)
	option("Next Stamped","codex_jump")
	option("Back","journal")
	label("Arrows / WASD Move    •    Enter Pick    •    Esc Back",Vector2(132,642),1016,15,accent,HORIZONTAL_ALIGNMENT_CENTER)

func residents_page():
	var rows:Array=[]
	for r in state.sheet.get("residents",[]):
		var met:String=r.attitude if r.met else "Unmet"
		rows.append("%s  (%s)   •   Tile [%s]   •   Attitude: %s"%[r.name,r.title,r.tile,met])
	rows.append("\nHearthcross Reputation: %+d   •   Nature: %s / %s"%[int(state.sheet.reputation),state.sheet.virtue,state.sheet.vice])
	sheet("Town Folk & Attitudes","\n".join(rows),false,548)
	option("Back","journal")

func powers_page():
	var sh:Dictionary=state.sheet
	sheet("Powers & Skills","Strain: +%d   •   Fatigue: %d/4\nUse thy powers or skills right here."%[int(sh.strain),state.fatigue],false,248,2)
	for p in sh.get("powers",[]):
		if p.field:
			option("Cast "+p.name+" (DC %d)"%int(p.fatigue_dc),"cast "+p.id,true)
	if state.depth>0:
		option("Stealth  (Sneak past)","stealth")
		option("Search  (Find traps)","search")
		option("Use Talent","talent")
	option("Conviction","conviction_menu")
	option("Back","journal")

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
	var sayings:=["The lady is stone. The water, less so.","She laughs. A silver coin pops out of thy ear.","Thy reflection runs away. Thou art still here.","The water boils. Yet it feels cold.","A single tear runs uphill.","Even thy boots stop squeaking.","A tiny voice asks if the coast is clear.","Someone has left a wet sock on the altar.","Thy face in the pool is twenty years older.","The water sings. It knows the rude verse.","A hand rises from the pool. It waves politely.","The stone shakes. A small fish looks ashamed.","She holds an empty bell. It rings for thee.","The lady sleeps. Thy reflection is wide awake."]
	small_scene("Saint of "+SAINT[i],"Lo! A fountain!\n"+sayings[i]+("\n(Already blessed — still clears Fatigue!)" if state.floor.drank else "\n(Clears Fatigue, heals & gives a Saint's gift!)"))
	option("Drink (Clear Fatigue)" if state.floor.drank else "Drink thereof","use",true)
	option("Leave it be","backui")

func crier():
	var news:=["First, head south to the well. Then go down. Mind the bit with teeth.","The Vault pays thee at midnight for napping. A fine job!","A warden keeps its wounds if ye run. Alas, so dost thou.","A mirror knows the way. It charges one good look.","A cold hero is a short tale. Find a hearth before thy toes resign.","The king banned loud bells. Naturally, we got louder ones."]
	small_scene("Hal, town crier",state.extra.news if state.journey.last_news else news[(int(state.bells)+int(state.minutes/1440.0))%news.size()])
	option("About the well","rumor")
	if world.people.has("pip"):option("Talk to Pip","pip")
	option("Good day, Hal","backui",true)

func draw_map():
	sheet(state.title+"    /    %02d"%state.depth,"Alas, thou art lost! Pull a chain or find a mark." if state.journey.lost else ("Walk Hearthcross, or jump to places thou hast seen." if state.depth==0 else "North is up. Only halls thou hast walked show."),false,482 if state.depth==0 else 564)
	if state.depth==0:
		grid.columns=3
	var dims:=Vector2i(state.map[0].length(),state.map.size())
	for y in dims.y:
		for x in dims.x:
			if state.journey.lost and (absf(x-state.x)>1 or absf(y-state.y)>1):continue
			if state.depth>0 and not state.floor.seen.has([float(x),float(y)]):
				continue
			var mark:String=state.map[y][x]
			var pitch:=22 if state.depth>0 else 24
			var pos:=Vector2(menu_x+x*pitch,204+y*pitch)
			if state.journey.lost:pos=Vector2(menu_x+195+(x-state.x)*22,335+(y-state.y)*22)
			var color:=Color("634836") if mark=="#" else Color("f8e7bd")
			if mark=="X" and not state.floor.trap.has([float(x),float(y)]):mark="."
			if (mark=="K" and state.floor.cleared) or (state.depth>0 and mark=="G" and state.floor.gate) or (mark=="B" and state.bells>=state.depth) or (mark=="C" and state.floor.side):mark="."
			if state.depth>0 and mark=="V" and state.floor.cache:mark="."
			if mark=="O" and state.hero.finds[int(state.depth)]:mark="."
			if mark=="T" and not state.floor.folded:mark="?"
			if x==state.x and y==state.y:
				mark="?" if state.journey.lost else ["▲","▶","▼","◀"][int(state.heading)]
				color=Color("c37d37")
			panel(pos,Vector2(pitch-1,pitch-1),color)
			if mark not in [".","#"]:
				label(mark,pos-Vector2(0,7),pitch,14,Color("332221"),HORIZONTAL_ALIGNMENT_CENTER)
	var legend:="I   Lantern Inn     H   Shrine\nP   Foundry          A   Vault\nM   Market Sq.      S   The Well\nG   Watchpost      N   Bell Row\nW   Frozen Canal   Y   Guild Alley\nV   Stronghouse" if state.depth==0 else "S   Lift        K   Warden     B   Bell\nF   Spring   U   Hearth       V   Chest\nJ    Rope     R   Mirror        D   Riddle\nL   Chain    G   Grille         T   Fold\nC   Hunter  X   Trap     N   Shelter\nQ   Notice   W   White lamp\nZ   Deadly ice    O   Keepsake\n\nCord   •   Up one for ¼ purse."
	label(legend,Vector2(menu_x+437,210),409,18,Color("41291c"))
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
		for mark in state.journey.visits.slice(0,7):
			if HOST.has(mark):
				option(HOST[mark].get_slice(" •",0),"visit "+mark)

func ledger():
	var notes:Array=state.extra.ledger
	if notes.is_empty():
		sheet("Thy Little Book","Read a sign, drink at a spring, or find a lamp to write thy first page.")
		option("Back","backui")
		return
	leaf=clampi(leaf,0,notes.size()-1)
	var note:Array=notes[leaf]
	var water:String="Spring untouched"
	if note[3]:water="Saint of "+SAINT[(int(note[0])-1)%14]+"     •     "+["Conviction","Silver","Apples","Bandage"][(int(note[0])-1)%4]
	if note.size()>4 and note[4]:water+="\nKeepsake   •   "+note[4]
	sheet("%02d    %s"%[note[0],note[1]],"%s\n\n%s\n\n%d lamps lit    /    %d pages"%[note[2],water,state.extra.saved,notes.size()],false,426)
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
	rows.append("\nFine cloaks give Charisma (+%d now). Every 2nd weapon tier gives +1 Attack."%maxi(0,state.cloak-2))
	rows.append("Keepsakes found   %d / 20     •     %s"%[state.hero.relics.size(),state.hero.relics.back() if state.hero.relics else "Seek O on thy map."])
	sheet("Thy Gear","\n".join(rows),false,523)
	option("Back","journal")

func skill_page():
	var sh:Dictionary=state.sheet
	var rows:=[
		"%s %s (%s)  •  Bonus Feat: %s  •  Reputation %+d"%[sh.background,sh.path_name,sh.role,sh.feat,int(sh.reputation)],
		"Feats & Powers: "+", ".join(sh.role_feats.slice(0,8))+(" ..." if sh.role_feats.size()>8 else ""),
		"Next Unlock: "+sh.next_unlock+"   •   Core: "+sh.core_ability,
		"Trained Skills (Lv+3 + Ability + Feats):"
	]
	for i in range(0,mini(sh.skills.size(),12),2):
		var a:Array=sh.skills[i]
		var b:Array=sh.skills[i+1] if i+1<sh.skills.size() else []
		rows.append("%s  %+d"%[a[0],a[2]]+("           /           %s  %+d"%[b[0],b[2]] if b else ""))
	rows.append("Use thy skills in town, talks, traps, and fights!")
	sheet("Feats & Skills","\n".join(rows),false,548)
	option("Back","journal")

func draw_sheet():
	var sh:Dictionary=state.sheet
	var a:Array=sh.abilities
	var rows:=[
		"%s  /  %s (%s)  •  Lv %d  •  %s  •  Conviction %d/%d"%[sh.background,sh.path_name,sh.role,state.level,state.condition,state.conviction,sh.conviction],
		"STR %+d     DEX %+d     CON %+d     INT %+d     WIS %+d     CHA %+d   •   Nature: %s / %s"%[a[0],a[1],a[2],a[3],a[4],a[5],sh.virtue,sh.vice],
		"Combat %+d   Attack %+d (Dmg +%d, Crit %d+)   Defense %d   Toughness %+d"%[sh.base,state.attack,int(sh.melee_damage),int(sh.crit_threat),state.defense,state.tough],
		"Fort %+d    Ref %+d    Will %+d   •   Fatigue %d/4   •   Strain +%d   •   Rep %+d"%[sh.fort,sh.reflex,sh.will,state.fatigue,int(sh.strain),int(sh.reputation)],
		"Wealth %+d   •   %d silver  /  %d banked (%.2f%%/day)   •   Bandages %d   •   Hunts %d/%d"%[sh.wealth,state.silver,state.bank,sh.rate/100.0,state.bandages,state.hero.hunts,sh.need],
		sh.breakdowns.defense
	]
	sheet(state.name,"\n".join(rows),false,378,3)
	option("Feats & Skills","skills",true)
	option("Gear","kit")
	option("Roll Log","log")
	option("Stamp Book","codex")
	option("Town Folk","residents")
	option("Powers","powers")
	if not state.foe:
		option("Bandage","heal")
		option("Notes","ledger")
		if state.depth>0:
			option("Return Cord","recall")
	option("Back","backui")

func service():
	var detail:String=state.msg
	var menu:String=state.menu
	var title:=menu
	var items: Array=[]
	var y:=245
	match menu:
		"Scene":
			var sc:Dictionary=state.get("scene",{})
			if sc.is_empty():
				option("Continue","close",true)
				return
			var att:String=String(sc.get("attitude","indifferent")).capitalize()
			var hdr:String="%s   •   Attitude: %s"%[sc.get("speaker","Stranger"),att]
			var body:String=hdr+"\n\n"+sc.get("prompt","")
			sheet(sc.get("title","A Meeting"),body,true,312,1)
			for ch in sc.get("choices",[]):
				var tag:String=""
				var can_use:bool=bool(ch.get("can_use",true))
				var tr:bool=bool(ch.get("trained",true))
				var pct:int=int(ch.get("chance_pct",100))
				if not can_use:
					tag=" [Need Power]" if ch.get("power_name") else " [Untrained!]"
				elif int(ch.get("dc",0))>0:
					tag=" [%d%%]"%pct if tr else " [Untrained %d%%]"%pct
				if ch.get("virtue"):tag+=" (%s)"%String(ch.virtue).capitalize()
				elif ch.get("vice"):tag+=" (%s)"%String(ch.vice).capitalize()
				option(ch.label+tag,ch.id,keys.is_empty() and can_use)
				key_buttons[-1].tooltip_text=ch.get("detail","")
				key_buttons[-1].set_meta("info",str(ch.get("more_info",ch.get("detail",""))))
				if not can_use:
					key_buttons[-1].modulate=Color(0.72,0.72,0.78,0.88)
			option("Step away","close")
			return
		"Post","Lamp","After":
			var tale:Array=state.extra.tale
			if menu=="Lamp":
				small_scene(tale[0],tale[2])
				option(tale[3]+("     •    Gain Conviction" if state.floor.lit else "     •    Warm this floor"),"mercy",true)
				option(tale[4]+"     •    Bank %d silver"%(20+2*state.depth),"money")
				option("Decide later","close")
			else:
				small_scene(tale[0],state.extra.clue,false)
				option("Close","close",true)
			return
		"Inn":
			title="The Lantern Inn"
			detail="“Bed and stew! 3 silver. Short? I bill the rats.”\nSleep heals all. Thy purse holds %d."%state.silver
			items=[["Sleep till morn","rest"]]
		"Bank":
			title="Ye Olde Vault"
			detail="Purse %d  /  Bank %d  /  Wealth %+d  /  CHA %+d\n%.2f%% daily  •  Next +%d interest, +%d pay\nLast paid %d silver. Leftover bits carry on."%[state.silver,state.bank,state.sheet.wealth,state.sheet.abilities[5],state.sheet.rate/100.0,state.sheet.interest_next,state.wealth,state.hero.interest]
			items=[["Bank all","deposit"],["Take all","withdraw"],["Take 10","ten"]]
		"Shop":
			title="Kindling & Co.    /    %d silver"%state.silver
			var p_note:String=" • Safe Curfew Sale!" if state.sheet.get("town_peace",false) else ""
			detail=("“Thy purse holds mostly purse.”" if "need more" in state.msg else ("“All blades tested. Hence the missing thumb.”" if "Kindling" in state.msg else state.msg))+"\nGear, Food & Belt"+p_note
			for g in state.sheet.gear:
				if g.tier<4:items.append(["%s   •   %d s"%[g.next,g.price],g.id])
			items.append_array([
				["Food & water ×3   •   3 s","supplies"],
				["Bandage   •   4 s","bandage"],
				["Alchemist's Fire   •   8 s","alchemists_fire"],
				["Warming Draught   •   7 s","warming_draught"],
				["Antitoxin   •   6 s","antitoxin"],
				["Smoke Bomb   •   8 s","smoke_bomb"],
				["Thieves' Picks   •   10 s","thieves_picks"]
			])
		"Shrine":
			title="The Thaw    /    Level %d %s"%[state.level,state.sheet.path_name]
			detail="Bells %d/20   •   Next: %s\n"%[state.bells,state.sheet.next_unlock]
			detail+="Hunts %d / %d   •   Wait at S to hunt.\n"%[state.hero.hunts,state.sheet.need]
			if state.bells==20 and not state.ended:items.append(["Ring all 20 bells","end"])
			if state.level<=state.bells and state.level<20 and state.hero.hunts<state.sheet.need:
				detail+="Thou needest %d more hunts, too."%(state.sheet.need-state.hero.hunts)
			elif state.level<=state.bells and state.level<20:
				var mfork = state.sheet.get("milestone_fork", null)
				if mfork is Array and mfork.size()==2:
					detail+="Level %d Choice! Pick one:\nA) %s\nB) %s"%[int(state.level)+1,mfork[0].name,mfork[1].name]
					y=356
					items.append(["Lv %d A: %s"%[int(state.level)+1,mfork[0].name],"advance 0"])
					items.append(["Lv %d B: %s"%[int(state.level)+1,mfork[1].name],"advance 1"])
				else:
					detail+="Reach Level %d! Get %s, boost stats, and heal all."%[int(state.level)+1,state.sheet.next_unlock]
					y=374
					items.append(["Level %d (%s)"%[int(state.level)+1,state.sheet.next_unlock],"advance"])
			else:detail+=("Huzzah! Max level reached!" if state.level==20 else "“Bring me a bell. I shall make thee slightly less breakable.”")
		"Bell":
			title="Voice %d of twenty"%state.bells
			detail+="\n\n"+("The blue ring lies south of O." if state.depth==1 else "Head back to S, or find chain L.")+"\nReturn cord: up 1 floor for ¼ purse."
			y=351
			items=[]
		"Lift":
			title="The Cage Lift"
			var last:=mini(20,int(state.bells)+1)
			if state.depth==0:
				items.append(["Go to floor %d"%last,"floor "+str(last)])
				if state.bells>0:items.append(["Pick old floor","depths"])
				detail="“Going down? Huzzah! The rope held twice today.”\nTake each new bell to the Shrine."
			else:
				detail="Floors 5, 10, 15 & 20 go straight home. Others climb 1. Wait at S to hunt."
				if state.sheet.express:items.append(["Up to town","town"])
				else:items.append(["Up to floor %d"%(state.depth-1),"up"])
				if state.depth<last:items.append(["Down to floor %d"%(state.depth+1),"floor "+str(int(state.depth)+1)])
		"Hearth":
			title="Cold Embers"
			detail="Warm this floor and clear 1 Fatigue. Takes 1 hour."
			items=[["Turn the crank","crank"]]
			if state.wizard and state.power:items.append(["Fire Shaping  (Risk Fatigue)","fire"])
		"Echo":
			title="Two-Bell Lock"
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
			title="Thou wakest at the Inn"
		"Dawn":
			title="The Twentieth Bell"
			var medal:String=String(state.sheet.get("medal","Bronze Thaw-Bringer"))
			var ib_tag:String="  ★ IRONBELL RIBBON" if bool(state.sheet.get("ironbell",false)) else ""
			detail+="\n\n%s (%s)  /  %d turns  /  %d rescues\nMedal: %s%s\nThe well ice cracks. A tiny brass key floats up, stamped 21.\n\nT W E N T Y   B E L O W   3.0   •   Huzzah!"%[state.name,state.sheet.get("path_name","Hero"),state.turn,state.falls,medal,ib_tag]
			detail+="\n%d lamps lit for lost folk."%state.extra.saved
			y=498
	var shop_y:int = 224 if menu=="Shop" else maxi(268,y)
	sheet(title,detail,menu=="Return" or (state.depth==0 and menu in ["Inn","Bank","Shop","Shrine","Lift"]),shop_y)
	if menu=="Shop":
		grid.add_theme_constant_override("v_separation",5)
	for pair in items:option(pair[0],pair[1],keys.is_empty())
	if state.depth==0 and menu in ["Inn","Bank","Shop","Shrine","Lift"]:
		option("Diplomacy (Attitude)","talk diplomacy")
		option("Gather Info (Tips)","talk gather")
		if menu=="Inn":option("Perform (Song)","talk perform")
		option("Any news?","gossip")
	option("Continue" if menu in ["Dawn","Rescue","Bell","Treasure"] else "Back","close")

func gossip():
	var tales:Dictionary={
		"I":["The stew froze last night. Good news! I now sell it by the slice.","Our guests keep ringing bells in their sleep. I charge extra for concerts.","A bell once ordered soup. Paid in change. Tipped poorly."],
		"H":["Fourteen saints, fourteen springs. The same face may greet thee twice.","Frost has reached the church door. The door now knocks back.","I hear a tiny bell beneath the last one. Pray tell me it is a mouse."],
		"P":["Buy a coat! My last buyer lost a fine nose to the cold.","Hit a troll with thy best trick when it starts to heal.","I sold the last kobold a crown. Small head. Great big plans."],
		"A":["Death takes half thy purse. My vault takes no such fee.","I pay thee each new day. Sleep at the inn and see for thyself.","Someone opened a vault in thy name a hundred years ago. Lovely handwriting."],
		"S":["Blue rings warp thee far! Check thy map after.","Lost? Pull the cord on thy map. I take one coin in four.","I have counted twenty stops. The rope has twenty-one knots."] }
	var index:=mini(2,int(state.bells/7.0))
	small_scene(HOST[state.tile],tales[state.tile][index])
	option("I thank thee","backui",true)

func depths():
	sheet("Old Floors","Pick a floor. The lift drops thee at the stair.",false,215)
	for i in range(page*10,mini(int(state.bells),page*10+10)):
		option("Floor %02d"%(i+1),"floor "+str(i+1))
	if state.bells>10:option("More floors","nextpage")
	option("Back","backui")

const KEYS={KEY_N:"toggle_minimap",KEY_J:"ledger",KEY_L:"inspect",KEY_V:"wait",KEY_F:"talent",KEY_W:"forward",KEY_UP:"forward",KEY_S:"back",KEY_X:"back",KEY_DOWN:"back",KEY_A:"left",KEY_LEFT:"left",KEY_D:"right",KEY_RIGHT:"right",KEY_E:"use",KEY_ENTER:"use",KEY_KP_ENTER:"use",KEY_SPACE:"use",KEY_TAB:"map",KEY_I:"journal",KEY_M:"motion",KEY_H:"heal",KEY_ESCAPE:"cancel",KEY_BACKSPACE:"cancel"}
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
			if number==8 and state.get("can_rewind",false):return "conviction rewind"
			if number<=6:return "choice"+str(number)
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
	if event is InputEventKey and event.pressed and not event.echo and event.keycode==KEY_SHIFT:
		if not (edit and edit.has_focus()) and not keys.is_empty():
			toggle_more_info()
			get_viewport().set_input_as_handled()
			return
	var cmd:=command_for(event)
	if cmd=="":return
	if edit and edit.has_focus():
		if cmd=="cancel":edit.release_focus()
		return
	get_viewport().set_input_as_handled()
	if info_open and cmd=="cancel":
		close_more_info()
		return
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
		if cmd=="map" and overlay=="" and state.get("foe") and int(state.get("foe_count",1))>1:
			command("target_next")
			return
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
	if cmd.begins_with("forge "):return "Welcome! The well lies south. Press Tab for thy map."
	if cmd.begins_with("floor "):return "Three steps east. At the rope, turn right." if state.depth==1 else "Seek the warden. Bring home the bell."
	if cmd=="close" and old.get("menu")=="Bell":return "Back to the Shrine! Use thy map's return cord."
	if cmd in ["left","right","close"]:return ""
	if cmd in ["back","forward"]:
		if state.x==old.get("x") and state.y==old.get("y"):return "Alas, the grille is locked." if "grille" in state.msg else "Thou hast found a wall."
		if state.tile in ["L","X","Z"]:return state.msg
		if state.tile=="Q":return state.extra.tale[0]+"   •   Brass sign"
		if state.tile=="W":return "Hark! A white lamp, kept lit for thee."
		if state.journey.cold_checks>old.journey.cold_checks and state.fatigue>old.fatigue:return "The cold bites. Fatigue rises."
		if subtitles and state.tile=="U":return "The hearth crackles." if state.floor.lit else "The hearth is cold. Light it for warmth!"
		if state.tile=="K" and state.floor.cleared:return "The warden is gone."
		if state.depth==1 and state.tile=="." and state.x==6 and state.y==1 and subtitles:return "Water splashes to the east."
		if state.depth==1 and state.x==7 and state.y==4:return "A blue ring glows ahead. It may warp thee."
		if state.tile=="J" and state.depth==1:return "South for trouble. East for a drink."
		if state.heat==0:return "Thy toes beg for a fire!"
		return ""
	if cmd=="use" and state.depth==0 and state.tile==".":return ""
	return state.msg

func hero_ready_clip() -> String:
	if not state.is_empty() and int(state.get("fatigue",0)) >= 3:
		return "114_"
	# 0=fighter, 1=wizard, 2=alyssa, 3=orinda, 4=regis, 5=alley_rogue, 6=barbarian, 7=bell_knight, 8=ranger, 9=psion, 10=bard
	var ready := ["082_","062_","072_","052_","082_","072_","082_","082_","072_","062_","052_"]
	return ready[clampi(active_model,0,ready.size()-1)]

func hero_guard_clip() -> String:
	var guard := ["116_","156_","136_","145_","163_","072_","116_","116_","136_","156_","145_"]
	return guard[clampi(active_model,0,guard.size()-1)]

func hero_melee_clip(heavy: bool) -> String:
	var normal := ["126_","153_","138_","147_","161_","Attack","126_","126_","138_","153_","147_"]
	var strong := ["125_","153_","138_","147_","160_","Attack","125_","125_","138_","149_","147_"]
	var idx := clampi(active_model,0,normal.size()-1)
	return strong[idx] if heavy else normal[idx]

func hero_cast_clip(support: bool) -> String:
	var off := ["125_","149_","138_","139_","160_","Attack","125_","139_","138_","149_","148_"]
	var sup := ["116_","148_","136_","139_","163_","072_","116_","139_","136_","148_","139_"]
	var idx := clampi(active_model,0,off.size()-1)
	return sup[idx] if support else off[idx]

func animate(actor: Node3D, pattern: String, loop := false):
	if actor.has_meta("double"):
		pattern={"Idle":hero_ready_clip(),"Hit":"26_","Attack":hero_melee_clip(false),"Defeat":"27_"}.get(pattern,pattern)
	if not actor.has_meta("player"):
		return
	var player: AnimationPlayer = actor.get_meta("player")
	var clips := player.get_animation_list()
	var fast_clips := ["Attack","153_","149_","148_","139_","161_","160_","147_","145_"]
	for clip in clips:
		if clip.begins_with(pattern):
			var anim: Animation = player.get_animation(clip)
			anim.loop_mode = Animation.LOOP_LINEAR if loop else Animation.LOOP_NONE
			var spd := 1.0
			if not loop and (pattern == "Attack" or pattern in fast_clips):
				spd = clampf(anim.length / 0.62, 1.0, 3.8)
			player.play(clip, 0.08, spd)
			return
	var is_act := pattern in ["149_","148_","153_","139_","125_","126_","138_","147_","160_","161_","Attack"]
	var fallback := "Attack" if is_act else "Idle"
	for clip in clips:
		if fallback in clip:
			var anim: Animation = player.get_animation(clip)
			anim.loop_mode = Animation.LOOP_LINEAR if (loop or fallback == "Idle") else Animation.LOOP_NONE
			var spd := clampf(anim.length / 0.56, 1.0, 3.8) if fallback == "Attack" else 1.0
			player.play(clip, 0.08, spd)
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
	clear_extra_foes()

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

func strike(cmd: String):
	var is_guard: bool = cmd in ["guard", "rally"]
	var is_cast: bool = cmd.begins_with("cast ") or (cmd == "power" and state.wizard)
	var is_heavy: bool = cmd in ["power", "power_attack", "all_out"]
	var support_cast: bool = cmd in ["cast cure", "cast ward", "cast light_shaping", "cast enhance_ability", "cast truth_reading", "cast mind_touch", "cast second_sight", "cast body_control", "cast elemental_resistance"] or (cmd == "power" and state.sheet.get("path", "") == "cleric")
	var cold_cast: bool = cmd == "cast cold_shaping"
	var msg_low: String = state.msg.to_lower()
	var is_crit: bool = "critical" in msg_low or "crit" in msg_low
	var is_sneak: bool = "sneak" in msg_low or "feint" in msg_low or cmd == "maneuver feint"
	if quick or testing:
		if is_guard:
			play_sound("block" if state.hero.shield else "guard")
		elif is_cast:
			play_sound("cure" if support_cast else ("cold" if cold_cast else "fire"))
		elif is_crit:
			play_sound("crit")
		elif is_sneak:
			play_sound("sneak")
		else:
			play_sound("blade")
		if state.msg.contains("Foe hits"):play_sound("hit")
		sync_extra_foes()
		return
	var ready_pat := hero_ready_clip()
	var foe_top: Vector3 = enemy.position + Vector3.UP * (float(enemy.get_meta("height", 1.6)) + 0.22) if is_instance_valid(enemy) else focus + Vector3.UP * 1.7
	var hero_top: Vector3 = hero.position + Vector3.UP * 1.95
	if is_guard:
		weapon.visible = true
		animate(hero, hero_guard_clip(), false)
		play_sound("block" if state.hero.shield else "guard")
		radiant_burst(0x9ed8ff)
		popup(hero_top, "BRACED!" if state.hero.shield else "GUARD!", COOL)
		await get_tree().create_timer(0.36).timeout
		animate(hero, ready_pat, true)
	else:
		var hit:bool=(not state.msg.begins_with("Thou ") and not state.msg.begins_with("You ")) or not state.msg.get_slice("/",0).contains("miss")
		var open_palm_cast: bool = is_cast and active_model in [1, 3]
		weapon.visible = not open_palm_cast
		var act_clip := hero_cast_clip(support_cast) if is_cast else hero_melee_clip(is_heavy)
		animate(hero, act_clip, false)
		if is_cast:
			if support_cast:
				play_sound("cure")
				radiant_burst(0xffe189)
				popup(hero_top, "BLESSED!" if "ward" in cmd else "RESTORED!", GOLD, true)
			else:
				play_sound("cold" if cold_cast else "fire")
				fire_arc(cold_cast)
		if not is_cast and not is_instance_valid(weapon_mount):
			var cut:=create_tween()
			var angle:=weapon.rotation.x
			cut.tween_property(weapon,"rotation:x",-.34,.07)
			cut.tween_property(weapon,"rotation:x",1.57,.14)
			cut.tween_property(weapon,"rotation:x",angle,.29)
		# Respect built-in forward root motion on 125_/126_/160_ so heroes never lunge through the foe!
		var step_dist := 0.08 if is_cast else (0.18 if act_clip in ["125_", "126_", "160_"] else 0.44)
		var origin := hero.position
		var tween := create_tween()
		tween.tween_property(hero,"position",origin+facing*step_dist,0.20)
		tween.tween_property(hero,"position",origin,0.31)
		await get_tree().create_timer(0.21).timeout
		if not is_cast:
			var p_cur:String=state.sheet.get("path","fighter")
			if p_cur=="ranger":play_sound("bow")
			elif p_cur=="bard" and ("inspire" in cmd or "fascinate" in cmd):play_sound("bard")
			elif is_crit:play_sound("crit")
			elif is_sneak:play_sound("sneak")
			else:play_sound("blade")
		elif state.sheet.get("path","")=="psion":
			play_sound("psion")
		if not support_cast:
			if hit and (not enemy.has_meta("player") or enemy.has_meta("beast")):
				var reaction:=create_tween()
				reaction.tween_property(enemy,"rotation:x",-0.33,0.1)
				reaction.tween_property(enemy,"rotation:x",-1.35 if state.phase=="Walk" else 0.0,0.23)
			if hit:
				animate(enemy,"Defeat" if state.phase=="Walk" else "Hit")
				impact(enemy.position-facing*.18+Vector3.UP*float(enemy.get_meta("height",1.6))*.54,is_cast)
				if is_crit:
					shake_cam(0.11)
					popup(foe_top, "CRITICAL HIT!", Color("ffe16b"), true)
				elif "stunn" in msg_low:
					shake_cam(0.08)
					popup(foe_top, "STUNNED!", Color("ffbb55"), true)
				elif "wound" in msg_low or "fell" in msg_low or "slain" in msg_low or state.phase == "Walk":
					shake_cam(0.085)
					popup(foe_top, "SLAIN!" if state.phase == "Walk" else "WOUNDED!", Color("ff6e54"), true)
				elif is_sneak:
					shake_cam(0.065)
					popup(foe_top, "SNEAK ATTACK!" if "sneak" in msg_low else "FLAT-FOOTED!", Color("d494ff"), true)
				elif "shaken" in msg_low:
					popup(foe_top, "SHAKEN!", Color("ffb972"))
				elif "prone" in msg_low:
					popup(foe_top, "TRIPPED!", Color("ffb972"))
				elif "assess" in cmd:
					popup(foe_top, "ASSESSED!", COOL)
				else:
					if is_cast: shake_cam(0.06)
					popup(foe_top, "HURT!" if "hurt" in msg_low else "HIT!", Color("ffd082"))
			else:
				popup(foe_top, "MISS", Color("b8cadb"))
			sync_extra_foes()
		step_light.light_color = Color("7ce8ff") if cold_cast else (Color("ff8837") if (is_cast and not support_cast) else Color("ffe6be"))
		step_light.light_energy = 4.6
		create_tween().tween_property(step_light,"light_energy",1.7,0.29)
		await get_tree().create_timer(0.52 if state.phase=="Walk" else 0.36).timeout
		step_light.light_color = Color("b4ddff")
		weapon.visible = true
		if state.phase == "Walk":
			animate(hero, "111_", false)
			play_sound("victory")
			popup(hero_top, "VICTORY!", GOLD, true)
			await get_tree().create_timer(0.52).timeout
		animate(hero, ready_pat, true)
	if state.phase=="Duel" and not state.msg.contains("Stunned"):
		animate(enemy,"Attack")
		for ef in extra_foes:
			if is_instance_valid(ef): animate(ef, "Attack")
		if enemy.has_method("thrust"):enemy.thrust()
		world.foe_attack_choreo(enemy, facing)
		await get_tree().create_timer(0.22).timeout
		if state.msg.contains("Foe hits"):
			animate(hero,"26_",false)
			play_sound("hit")
			shake_cam(0.08)
			popup(hero_top, "WOUNDED!" if "wound" in msg_low else "HURT!", Color("ff7661"), "wound" in msg_low)
		else:
			if state.hero.shield: play_sound("block")
			popup(hero_top, "BLOCKED!" if state.hero.shield else "DODGED!", COOL)
		await get_tree().create_timer(0.31).timeout
		animate(enemy,"Idle",true)
		for ef in extra_foes:
			if is_instance_valid(ef): animate(ef, "Idle", true)
		animate(hero, ready_pat, true)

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
	if cmd=="use" and overlay=="" and not state.is_empty() and state.tile=="F":
		overlay="Spring"
		sync_ui()
		return
	if cmd=="use" and not state.is_empty() and state.tile=="." and state.depth==0 and state.menu=="":
		overlay="Crier"
		sync_ui()
		return
	if cmd in ["origins","done","zero","preset","review","next_virtue","next_vice"] or cmd.begins_with("take") or cmd.begins_with("add") or cmd.begins_with("gift") or cmd.begins_with("study"):
		var prev_selection:=keys.find(cmd)
		var prior:=overlay
		if cmd=="origins":overlay="Origins"
		if cmd=="review":overlay="Review"
		if cmd=="next_virtue":virtue_idx=(virtue_idx+1)%VIRTUE_NAMES.size()
		if cmd=="next_vice":vice_idx=(vice_idx+1)%VICE_NAMES.size()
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
	if cmd in ["codex_prev","codex_next","codex_lv_down","codex_lv_up","codex_jump"]:
		var prev_sel:=keys.find(cmd)
		var list:Array=state.sheet.get("codex",[])
		if not list.is_empty():
			if cmd=="codex_prev":
				codex_idx=posmod(codex_idx-1,list.size())
				codex_level=int(list[codex_idx].get("base_level",1))
			elif cmd=="codex_next":
				codex_idx=posmod(codex_idx+1,list.size())
				codex_level=int(list[codex_idx].get("base_level",1))
			elif cmd=="codex_lv_down":
				codex_level=maxi(int(list[codex_idx].get("base_level",1)),codex_level-1)
			elif cmd=="codex_lv_up":
				codex_level=mini(int(list[codex_idx].get("max_level",20)),codex_level+1)
			elif cmd=="codex_jump":
				for step in range(1,list.size()+1):
					var cand:int=(codex_idx+step)%list.size()
					if list[cand].get("seen",false):
						codex_idx=cand
						codex_level=int(list[cand].get("base_level",1))
						break
		sync_ui()
		if prev_sel>=0 and prev_sel<key_buttons.size():
			selection=prev_sel
			highlight()
		return
	if cmd in ["skills","kit","codex","residents","powers","maneuvers","conviction_menu","parley_menu"]:
		overlay={"skills":"Skills","kit":"Kit","codex":"Codex","residents":"Residents","powers":"Powers","maneuvers":"Maneuvers","conviction_menu":"Conviction","parley_menu":"Parley"}[cmd]
		if cmd=="codex":
			var list:Array=state.sheet.get("codex",[])
			for i in list.size():
				if list[i].get("seen",false):
					codex_idx=i
					codex_level=int(list[i].get("base_level",1))
					break
		sync_ui()
		return
	if cmd.begins_with("slot"):
		birth_feat=0
		birth_skill=0
		bg_idx=0
		path_id="fighter"
		role_wizard=false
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
		"toggle_minimap":
			minimap_on=not minimap_on
			sync_ui()
			return
		"toggle_roll_detail":
			show_roll_detail=not show_roll_detail
			sync_ui()
			return
		"toggle_ironbell":
			ironbell_mode=not ironbell_mode
			preview()
			return
		"create","fighter","defender","barbarian","bell_knight","ranger","wizard","cleric","psion","bard","thief","assassin","nextlook","prevlook","nextbg":
			overlay="Create"
			if cmd in PATH_LIST:
				path_id=cmd
				role_wizard=cmd in ["wizard","cleric","psion"]
				var default_looks := {"fighter":0,"wizard":1,"assassin":2,"cleric":3,"defender":4,"thief":5,"barbarian":6,"bell_knight":7,"ranger":8,"psion":9,"bard":10}
				choice = default_looks.get(cmd, 0)
			if cmd=="nextbg":bg_idx=(bg_idx+1)%BG_NAMES.size()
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
			cmd="forge %d %s %d %s %s"%[slot,path_id,choice,draft_csv(),nickname.replace("\n"," ").replace("\r"," ")]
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
			elif overlay in ["Skills","Kit","Codex","Residents","Powers"]:overlay="Sheet"
			elif overlay in ["Maneuvers","Conviction","Parley"]:overlay=""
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
	elif cmd=="guard":play_sound("block" if state.hero.shield else "guard")
	elif cmd=="fire":play_sound("fire")
	elif cmd=="rage":
		play_sound("rage")
		if is_instance_valid(hero):
			radiant_burst(0xff6b38)
			popup(hero.position + Vector3.UP * 1.95, "RAGE!", Color("ff7c4c"), true)
	elif cmd=="inspire":
		play_sound("bard")
		if is_instance_valid(hero):
			radiant_burst(0xffdd78)
			popup(hero.position + Vector3.UP * 1.95, "INSPIRE!", GOLD, true)
	elif cmd=="smite":
		play_sound("cure")
		if is_instance_valid(hero):
			radiant_burst(0xfff0a0)
			popup(hero.position + Vector3.UP * 1.95, "SMITE PRIMED!", GOLD, true)
	elif cmd=="conviction rewind":
		play_sound("rewind")
		if is_instance_valid(hero):
			radiant_burst(0xffe189)
			popup(hero.position + Vector3.UP * 1.95, "REWIND!", GOLD, true)
	if state.depth==0:
		apply_town_sky()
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
	elif state.tile=="L" and old.get("tile")!="L" and old.get("depth")==state.depth and Vector3(state.x*5,0,state.y*5).distance_to(focus)>5.1:ring(1.7,true)
	elif state.level>old.get("level",state.level):ring(0.75)
	if old.get("foe"):
		var combat_act:bool=cmd in ["power","attack","guard","rally","power_attack","defensive","all_out","accurate"] or cmd.begins_with("cast ") or cmd.begins_with("maneuver ") or cmd.begins_with("use ")
		# Immediately dismiss Tactics / Conviction / Parley submenu BEFORE strike animation plays!
		combat_animating=true
		sync_ui()
		if combat_act and state.turn!=old.turn:
			await strike(cmd)
		combat_animating=false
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
			if is_instance_valid(target_ring):target_ring.queue_free()
			clear_extra_foes()
			enemy=world.creature(int(state.foe.kind),int(state.foe.level))
			shade(enemy)
			var tr:=TorusMesh.new()
			tr.inner_radius=0.68
			tr.outer_radius=0.75
			target_ring=world.part(enemy,tr,Vector3.UP*0.04,0xffcf58,true)
			target_ring.visible=int(state.get("foe_count",1))>1
			equip()
			hero.position=focus-facing
			enemy.position=focus+facing*0.97
			hero.look_at(focus,Vector3.UP,true)
			enemy.look_at(focus,Vector3.UP,true)
			animate(hero,hero_ready_clip(),true)
			animate(enemy,"Idle",true)
			sync_extra_foes()
			await swing(1)
	elif state.foe and cmd=="target_next":
		# Visually swap front enemy mesh cleanly when cycling targets!
		if is_instance_valid(enemy):enemy.queue_free()
		clear_extra_foes()
		enemy=world.creature(int(state.foe.kind),int(state.foe.level))
		shade(enemy)
		var tr:=TorusMesh.new()
		tr.inner_radius=0.68
		tr.outer_radius=0.75
		target_ring=world.part(enemy,tr,Vector3.UP*0.04,0xffcf58,true)
		enemy.position=focus+facing*0.97
		enemy.look_at(focus,Vector3.UP,true)
		animate(enemy,"Idle",true)
		sync_extra_foes()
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
	for cmd in ["slot0","wizard","nextlook","prevlook"]:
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
	await inject(KEY_KP_8)
	await inject(KEY_KP_8)
	if state.tile!="H":
		fail("WASD and keypad route failed")
		return
	await inject(KEY_KP_5)
	await shot("shrine")
	await inject(KEY_ESCAPE)
	await inject(KEY_2)
	await inject(KEY_2)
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
	await travel("M")
	await command("use")
	await shot("crier")
	if state.menu=="Scene":
		await command("close")
	await travel("N")
	await shot("bell_row")
	await travel("S")
	await command("use")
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
	await command("maneuvers")
	await shot("tactics")
	await command("backui")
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
	await command("codex")
	await shot("bestiary")
	await command("journal")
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
		for _step in 2:
			await command("forward")
			while state.foe:
				await command("rally" if state.health.disabled and state.conviction>0 else ("power" if state.power else "attack"))
			if state.menu=="Scene":
				await command("close")
			if state.depth!=1:break
		if state.depth==1 and state.tile=="L" and state.journey.lost:break
		if state.menu!="":await command("close")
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
	await command("advance")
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
			if paths.has(q) or state.map[q.y][q.x] in ["#","T"] or (state.depth>0 and state.map[q.y][q.x]=="G" and not state.floor.gate):continue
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
		if state.menu=="Scene":
			await command("close")
		if state.depth!=d:
			await command("close")
			return false
		if state.condition not in ["Sound","Hale"] and state.bandages>0:await command("heal")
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
				if state.depth>0:
					if state.menu=="Scene":await command("close")
				if d==20:
					await command("end")
					if not state.ended or state.menu!="Dawn":
						fail("Missing ending")
						return
				else:
					await command("advance")
				await command("close")
				print("Path ",role_id," • floor ",d," • turns ",state.turn)
				break
			if state.bells!=d or state.level!=mini(20,d+1):
				fail("Failed to complete "+str(d))
				return
		await command("roster")
	print("PASS | Fighter and Wizard completed the twenty-floor campaign")
	shutdown()

func soak_all_paths():
	for pid in PATH_LIST:
		await command("slot0")
		if overlay == "Replace":
			await command("create")
		await command(pid)
		await command("origins")
		await command("preset")
		await command("done")
		await command("review")
		await command("start")
		if state.is_empty() or state.sheet.path != pid:
			fail("Soak failed to create path " + pid)
			return
		# Visit Market Square & Bell-Ringer's Row, then descend to Floor 1, clear Warden, claim Bell & advance to Lv 2!
		await travel("N")
		await command("use")
		if state.menu == "Scene": await command("close")
		await travel("S")
		await command("use")
		await command("floor 1")
		for attempt in 12:
			if state.depth == 0:
				await command("close")
				await travel("I")
				await command("use")
				await command("rest")
				await travel("S")
				await command("use")
				await command("floor 1")
			if not await travel("K"): continue
			if not await travel("B"): continue
			await command("use")
			await command("close")
			if await travel("S"):
				await command("use")
				await command("town")
			break
		if state.bells < 1:
			fail("Soak path failed to claim Bell 1: " + pid)
			return
		await travel("H")
		await command("use")
		await command("advance")
		if state.level != 2:
			fail("Soak path failed to advance to Lv 2: " + pid)
			return
		await command("close")
		print("SOAK OK | ", state.sheet.path_name, " (look ", state.look, ") • Lv 2 • turns ", state.turn)
		await command("roster")
	print("PASS | All 11 True20 Role-Paths verified end-to-end in Godot!")
	shutdown()
