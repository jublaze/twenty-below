extends Node

# Preserve each room's musical position while another theme is playing.
const THEMES=["hearth","bellworks","cistern","ward","forge","choir","duel"]
const FX={"step":"feet","blade":"blade","hit":"impact","fire":"ember","chain":"chain","coin":"coins","water":"water","fold":"fold","vow":"vow","guard":"parry"}
var voices:Dictionary={}
var fades:Dictionary={}
var cue:=""
var enabled:=true
var music_volume:=65
var effects_volume:=85

func configure(active:bool):
	enabled=active
	for bus in ["Score","Effects"]:
		if AudioServer.get_bus_index(bus)<0:
			AudioServer.add_bus()
			AudioServer.set_bus_name(AudioServer.bus_count-1,bus)
	mix()
	for id in FX:
		var fx:=new_voice(FX[id],false)
		fx.volume_db=-5 if id!="step" else -14
		fx.max_polyphony=4
		voices[id]=fx

func mix():
	for bus in ["Score","Effects"]:
		var idx:=AudioServer.get_bus_index(bus)
		var v:=music_volume if bus=="Score" else effects_volume
		AudioServer.set_bus_volume_db(idx,linear_to_db(maxf(.001,v*.01)))
		AudioServer.set_bus_mute(idx,v==0)

func new_voice(id:String,music:bool)->AudioStreamPlayer:
	var player:=AudioStreamPlayer.new()
	add_child(player)
	var track:=AudioStreamOggVorbis.load_from_file(ProjectSettings.globalize_path("res://sound/"+id+".ogg"))
	if not track or track.get_length()<(30 if music else .3):
		push_error("Missing audio cue "+id)
		return player
	track.loop=music
	player.stream=track
	player.bus="Score" if music else "Effects"
	return player

func move_to(depth:int,fighting:bool):
	var next:String=THEMES[6 if fighting else ceili(depth/4.0)]
	if next==cue:return
	cue=next
	if not voices.has(next):
		voices[next]=new_voice(next,true)
		voices[next].volume_db=-55
	if not enabled:return
	for id in THEMES:
		if not voices.has(id):continue
		var p:AudioStreamPlayer=voices[id]
		if fades.has(id):fades[id].kill()
		if next==id:
			if p.stream_paused:p.stream_paused=false
			elif not p.playing:p.play()
		elif p.stream_paused or not p.playing:continue
		var blend:=create_tween().set_trans(Tween.TRANS_SINE)
		fades[id]=blend
		blend.tween_property(p,"volume_db",(-6.0 if fighting else -8.0) if next==id else -55.0,.65 if fighting else 1.55)
		if next!=id:blend.tween_property(p,"stream_paused",true,0)

func play(id:String):
	if enabled:
		var p:AudioStreamPlayer=voices[id]
		p.pitch_scale=randf_range(.96,1.04)
		p.play()

func stop():
	for fade in fades.values():fade.kill()
	for p in voices.values():p.stop()
