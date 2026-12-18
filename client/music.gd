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
	for sid in ["crit","cure","sneak","block","rewind","cold"]:
		var sp:=AudioStreamPlayer.new()
		add_child(sp)
		sp.stream=synth_fx(sid)
		sp.bus="Effects"
		sp.volume_db=-7.5
		sp.max_polyphony=4
		voices[sid]=sp

func synth_fx(kind:String)->AudioStreamWAV:
	var sr:=22050
	var dur:float={"crit":0.78,"cure":0.92,"sneak":0.36,"block":0.42,"rewind":0.85,"cold":0.58}.get(kind,0.5)
	var samples:=int(sr*dur)
	var data:=PackedByteArray()
	data.resize(samples*2)
	var rng:=RandomNumberGenerator.new()
	rng.seed=kind.hash()
	for i in samples:
		var t:=float(i)/sr
		var u:=t/dur
		var v:=0.0
		match kind:
			"crit":
				# Resonant bronze bell chime + crisp steel bite
				var env:=minf(t*240.0,1.0)*exp(-4.2*t)
				var w:=TAU*587.33*t
				v=(0.48*sin(w)+0.28*sin(1.5*w)+0.18*sin(2.756*w)+0.12*sin(4.08*w))*env
				v+=rng.randf_range(-0.35,0.35)*exp(-38.0*t)
			"cure":
				# Warm ascending sacred triad shimmer (D4 -> F#4 -> A4 -> D5)
				var env:=minf(t*18.0,1.0)*exp(-2.8*t)
				var n1:=sin(TAU*293.66*t)
				var n2:=sin(TAU*369.99*t)*clampf((t-0.07)*10.0,0.0,1.0)
				var n3:=sin(TAU*440.0*t)*clampf((t-0.14)*10.0,0.0,1.0)
				var n4:=sin(TAU*587.33*t)*clampf((t-0.22)*10.0,0.0,1.0)
				v=(0.30*n1+0.25*n2+0.25*n3+0.28*n4)*env
			"sneak":
				# Quick razor-sharp steel whistle + backstab sting
				var f:=lerpf(1950.0,620.0,u*u)
				var env:=minf(t*180.0,1.0)*exp(-9.5*t)
				v=(0.55*sin(TAU*f*t)+0.22*sin(TAU*f*2.1*t)+rng.randf_range(-0.38,0.38)*exp(-24.0*t))*env
			"block":
				# Heavy steel shield clang with metallic overtones
				var env:=minf(t*320.0,1.0)*exp(-8.5*t)
				v=(0.45*sin(TAU*318.0*t)+0.32*sin(TAU*492.0*t)+0.22*sin(TAU*845.0*t)+rng.randf_range(-0.4,0.4)*exp(-45.0*t))*env
			"rewind":
				# Ethereal reverse-bell time-fold shimmer
				var rt:=dur-t
				var env:=pow(u,1.8)*minf(1.0,(1.0-u)*22.0)
				var f:=lerpf(330.0,660.0,u)
				v=(0.45*sin(TAU*f*rt)+0.28*sin(TAU*f*1.5*rt)+0.18*sin(TAU*f*2.02*rt))*env
			"cold":
				# Crystalline frost crackle & chime
				var env:=minf(t*90.0,1.0)*exp(-4.8*t)
				var shimmer:=0.32*sin(TAU*1318.5*t)+0.24*sin(TAU*1760.0*t)+0.18*sin(TAU*2637.0*t)
				var crackle:=rng.randf_range(-0.45,0.45)*(0.5+0.5*sin(TAU*42.0*t))*exp(-7.0*t)
				v=(shimmer+crackle)*env
		data.encode_s16(i*2,int(clampf(v,-0.98,0.98)*32000.0))
	var wav:=AudioStreamWAV.new()
	wav.mix_rate=sr
	wav.format=AudioStreamWAV.FORMAT_16_BITS
	wav.data=data
	return wav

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
