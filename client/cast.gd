extends Node3D

# Small jointed miniatures. Local +Z is forward.
const HIDE = [0xba5833,0x789549,0x607850,0xc2875f,0xe1aa8e,0x497e70,0x8d5138,0x62798c,0x819f99,0x714836,0xa58a55,0x95adc5,0xcdadd0,0x8b3028,0x2a7374]
const CLOTH = [0x32645c,0x68404d,0x763c24,0x175765,0x294772,0x64503e,0x5b404c,0x323454,0x363745,0x682d31,0x5c3833,0x395875,0x6e203e,0x322338,0x1c4056]
const BONE=0xedd9ac
const TRIM=0xd39847
const DARK=0x271c24
const LEATHER=0x663c2d
const STEEL=0x73869a
var paintbook:={}
var chest:Node3D
var skull:Node3D
var weapon_arm:Node3D
var phase:=0.0

func wing(x:float,skin:int,cloth:int,bird:bool):
	var root:=Vector3(x*0.18,0.42,-0.15)
	var joint:=Vector3(x*0.47,0.86,-0.45)
	var peak:=Vector3(x*0.61,1.04,-0.88)
	link(chest,root,joint,0.099,0.068,skin)
	link(chest,joint,peak,0.07,0.034,skin)
	link(chest,joint,joint+Vector3(x*0.09,0.18,-0.046),0.06,0,BONE)
	var sail:=ImmediateMesh.new()
	var mat:=StandardMaterial3D.new()
	mat.cull_mode=BaseMaterial3D.CULL_DISABLED
	mat.vertex_color_use_as_albedo=true
	sail.surface_begin(Mesh.PRIMITIVE_TRIANGLES,mat)
	var edge:=[root,Vector3(x*0.31,0.045,-0.59),Vector3(x*0.44,0.25,-0.84),Vector3(x*0.57,0.53,-0.99),peak]
	var shade:=Color.hex((cloth<<8)|255)
	for j in range(4):
		var a:Vector3=edge[j]
		var b:Vector3=edge[j+1]
		var mid:=a.lerp(b,0.5).lerp(joint,0.139)
		if j>0:link(chest,joint,a,0.041,0.012,skin)
		for ends in [[a,mid],[mid,b]]:
			var norm:Vector3=(ends[0]-joint).cross(ends[1]-joint).normalized()
			for point in [joint,ends[0],ends[1]]:
				sail.surface_set_normal(norm)
				sail.surface_set_color(shade.lightened(0.41 if point==joint else 0.06))
				sail.surface_add_vertex(point)
			if bird:link(chest,joint,ends[1]+Vector3(0,-0.13,-0.12),0.084,0.009,cloth if j%2 else BONE)
	sail.surface_end()
	var wing_node:=MeshInstance3D.new()
	wing_node.mesh=sail
	chest.add_child(wing_node)

func pivot(parent:Node3D,p:Vector3)->Node3D:
	var child:=Node3D.new()
	parent.add_child(child)
	child.position=p
	return child

func mesh(parent:Node3D,shape:Mesh,p:Vector3,tint:int)->MeshInstance3D:
	var node:=MeshInstance3D.new()
	if not paintbook.has(tint):
		var mat:=StandardMaterial3D.new()
		mat.albedo_color=Color.hex((tint<<8)|255)
		if tint in [TRIM,STEEL]:
			mat.metallic=0.52
			mat.roughness=0.36
		if tint in [0xf8bd40,0x8ef5ff,0xff4116]:
			mat.emission_enabled=true
			mat.emission=mat.albedo_color
			mat.emission_energy_multiplier=1.6
		paintbook[tint]=mat
	parent.add_child(node)
	node.mesh=shape
	node.material_override=paintbook[tint]
	node.position=p
	return node

func oval(parent:Node3D,p:Vector3,r:Vector3,c:int)->MeshInstance3D:
	var ball:=SphereMesh.new()
	ball.radial_segments=16
	ball.rings=10
	var n:=mesh(parent,ball,p,c)
	n.scale=r*2.0
	return n

func link(parent:Node3D,a:Vector3,b:Vector3,r:float,s:float,c:int)->MeshInstance3D:
	var taper:=CylinderMesh.new()
	taper.bottom_radius=r
	taper.top_radius=s
	taper.height=a.distance_to(b)
	taper.radial_segments=12
	taper.rings=1
	var n:=mesh(parent,taper,(a+b)*0.5,c)
	n.quaternion=Quaternion(Vector3.UP,(b-a).normalized())
	return n

func make(k:int,level:int):
	if k>=15:
		wanderer(k,level)
		return
	var skin:int=HIDE[k]
	var cloth:int=CLOTH[k]
	var beast:=k in [0,6,9,14]
	var horns:=k in [0,9,13,14]
	var huge:=k in [5,9,10,11,13]
	var knight:=k in [2,3,6,9,11] or (level>=16 and k!=14)
	var eye:=0x8ef5ff if k in [7,8,11] else (0xff4116 if k in [12,13] else 0xf8bd40)
	scale=Vector3(1.14 if huge else 1.0,1.0,1.0)*(0.86 if k in [0,1,3] else (1.01 if huge else 0.95))
	chest=pivot(self,Vector3(0,0.58,0))
	skull=pivot(chest,Vector3(0,0.81,0.16))
	oval(chest,Vector3(0,0.28,0),Vector3(0.33,0.399,0.28),cloth)
	link(chest,Vector3(0,0.02,0),Vector3(0,0.51,0),0.265,0.35,STEEL if knight else cloth)
	link(chest,Vector3(0,-0.08,0),Vector3(0,0.15,0),0.345,0.27,cloth)
	link(chest,Vector3(0,0.018,0),Vector3(0,0.111,0),0.335,0.314,LEATHER)
	oval(chest,Vector3(0,0.06,0.323),Vector3(0.078,0.058,0.026),TRIM)
	link(chest,Vector3(-0.245,0.47,0.208),Vector3(0.227,0.1,0.222),0.056,0.05,LEATHER)
	for i in 4:
		oval(chest,Vector3(0,0.18+i*0.085,0.3+i*0.01),Vector3.ONE*0.021,TRIM)
	oval(chest,Vector3(0,0.52,0.025),Vector3(0.41,0.11,0.37),0x8b282c if k!=12 else 0x261620)
	oval(skull,Vector3.ZERO,Vector3(0.365,0.35,0.34),skin)
	oval(skull,Vector3(0,-0.157,0.15),Vector3(0.31,0.188,0.244),skin)
	if beast:
		oval(skull,Vector3(0,-0.089,0.35),Vector3(0.255,0.146,0.246),skin)
		oval(skull,Vector3(0,-0.222,0.324),Vector3(0.225,0.068,0.219),0xd9a363)
		oval(skull,Vector3(0,-0.061,0.55),Vector3(0.131,0.076,0.068),DARK)
		link(chest,Vector3(0,0.02,-0.2),Vector3(0,0.0,-0.54),0.18,0.115,skin)
		link(chest,Vector3(0,0,-0.54),Vector3(0,0.12,-0.85),0.12,0.055,skin)
		link(chest,Vector3(0,0.12,-0.85),Vector3(0,0.31,-0.96),0.06,0,skin)
	else:
		oval(skull,Vector3(0,-0.05,0.338),Vector3(0.092,0.085,0.119),skin)
		oval(skull,Vector3(0,-0.179,0.369),Vector3(0.16,0.032,0.041),DARK)
	if knight:
		oval(skull,Vector3(0,0.174,-0.04),Vector3(0.391,0.239,0.346),0x414856)
		link(skull,Vector3(0,0.129,-0.025),Vector3(0,0.17,-0.025),0.406,0.403,TRIM)
		if level>=16:
			for i in range(-2,3):
				link(skull,Vector3(i*0.118,0.315,0.15),Vector3(i*0.149,0.56-abs(i)*0.063,0.166),0.084,0,TRIM)
	else:
		for i in range(5):
			var t:float=i*0.49
			var q:=Vector3(0,cos(t)*0.295,-sin(t)*0.295)
			link(skull,q,q*1.38+Vector3(0,0.03,-0.095),0.092,0,0x823023 if beast else DARK)
	for s in [-1.0,1.0]:
		var x:float=s
		var knee:=Vector3(x*0.19,0.336,0.111)
		var boot:=Vector3(x*0.232,0.129,-0.032)
		link(self,Vector3(x*0.157,0.625,0),knee,0.131,0.112,0x3e3034)
		link(self,knee,boot,0.135,0.101,LEATHER)
		oval(self,boot+Vector3(0,-0.014,0.081),Vector3(0.144,0.107,0.224),0x3e2826)
		oval(self,knee,Vector3(0.114,0.104,0.112),STEEL if knight else LEATHER)
		for j in 3:
			link(self,boot+Vector3(0.068*(j-1),-0.036,0.23),boot+Vector3(0.08*(j-1),-0.095,0.34),0.044,0,BONE if beast else DARK)
		var arm:=pivot(chest,Vector3(x*0.343,0.42,0))
		if x>0:weapon_arm=arm
		oval(arm,Vector3.ZERO,Vector3(0.178,0.16,0.173),STEEL if knight else LEATHER)
		link(arm,Vector3(0,-0.035,0),Vector3(0,-0.068,0),0.184,0.186,TRIM)
		if huge or knight:link(arm,Vector3(0,0.093,0),Vector3(x*0.12,0.263,0.04),0.065,0,BONE)
		var elbow:=Vector3(x*0.118,-0.247,-0.015)
		var fist:=Vector3(x*0.104,-0.32,0.34)
		link(arm,Vector3.ZERO,elbow,0.121,0.091,skin)
		link(arm,elbow,fist,0.105,0.089,LEATHER)
		link(arm,elbow.lerp(fist,0.6),elbow.lerp(fist,0.78),0.114,0.107,TRIM)
		oval(arm,fist,Vector3(0.117,0.109,0.109),skin)
		if x>0 and k==14:
			for i in 3:link(arm,fist+Vector3(0.06*i-0.06,0,0.048),fist+Vector3(0.09*i-0.09,-0.1,0.208),0.041,0,BONE)
		elif x>0:
			var tip:=fist+Vector3(0,0.637,0.35)
			link(arm,fist-Vector3(0,0.42,0.22),tip,0.031,0.028,LEATHER)
			link(arm,tip-Vector3(0,0.109,0.057),tip,0.053,0.052,TRIM)
			link(arm,tip,tip+Vector3(0,0.23,0.117),0.083,0,STEEL if k!=13 else eye)
			if huge or k in [2,3]:
				oval(arm,tip,Vector3(0.095,0.13,0.176),STEEL)
				link(arm,tip,tip+Vector3(0,-0.09,0.24),0.101,0,BONE)
		elif k not in [4,7,8,12,13,14]:
			for j in 3:
				var mid:=fist+Vector3(-0.074-j*0.026,0.022,0.078)
				var radius:float=[0.284,0.249,0.091][j]
				oval(arm,mid,Vector3(0.058,radius,radius),[TRIM,cloth,TRIM][j])
		var pos:=Vector3(x*0.238,0.014,0.214)
		oval(skull,pos,Vector3(0.124,0.122,0.119),DARK)
		oval(skull,pos+Vector3(x*0.04,0,0.034),Vector3(0.091,0.088,0.09),eye)
		oval(skull,pos+Vector3(x*0.103,0,0.074),Vector3(0.021,0.074,0.022),DARK)
		oval(skull,pos+Vector3(x*0.096,0.044,0.092),Vector3.ONE*0.016,0xfff9ed)
		link(skull,Vector3(x*0.119,0.075,0.33),Vector3(x*0.369,0.16,0.129),0.059,0.047,0x442b2b)
		link(skull,Vector3(x*0.286,0.056,-0.06),Vector3(x*0.526,0.217,-0.234),0.125,0,skin)
		oval(skull,Vector3(x*0.387,0.048,-0.082),Vector3(0.026,0.055,0.042),TRIM)
		if horns:
			var mid:=Vector3(x*0.401,0.31,-0.19)
			link(skull,Vector3(x*0.241,0.21,-0.064),mid,0.108,0.066,0xc39664)
			link(skull,mid,Vector3(x*0.415,0.486,-0.35),0.069,0,BONE)
		if beast:
			for j in 3:
				link(skull,Vector3(x*(0.19-0.029*j),-0.149,0.4+j*0.055),Vector3(x*(0.195-0.028*j),-0.239,0.41+j*0.054),0.032,0,BONE)
		elif k in [2,5,8,10,12]:
			link(skull,Vector3(x*0.145,-0.221,0.362),Vector3(x*0.174,-0.09,0.424),0.047,0,BONE)
		if k==5:
			for j in 4:
				oval(skull,Vector3(x*0.32,0.018-j*0.06,-0.06*j),Vector3.ONE*(0.047+j*0.01),0x356354)
		if k in [7,8,12]:
			link(chest,Vector3(x*0.235,0.46,-0.15),Vector3(x*0.29,-0.39,-0.45),0.18,0.041,cloth)
			link(skull,Vector3(x*0.25,0.26,-0.017),Vector3(x*0.25,-0.25,-0.15),0.165,0.038,0x1b1b2b)
		if k in [4,12,13,14]:
			wing(x,skin,cloth,k==4)
		if k in [3,11]:
			for j in 3:
				var a:=Vector3(x*(0.047+j*0.073),-0.18,0.32)
				link(skull,a,a+Vector3(0,-0.36+j*0.059,0.037),0.084,0.018,0xd79b5e if k==3 else BONE)

var reach:=0.0

func wanderer(k:int,level:int):
	var ice:=0x8ef5ff
	var rat:=k==15
	var spider:=k==18
	var fur:=0x775046 if rat else (0x354160 if spider else 0x677887)
	var blaze:=0xdf9a84 if rat else (0x70cfcd if spider else 0xd8e6ec)
	chest=pivot(self,Vector3.UP*0.58)
	weapon_arm=pivot(chest,Vector3.ZERO)
	scale=Vector3.ONE*(0.72 if rat else (0.76 if spider else 1.0))*(0.96+level*0.006)
	if k==17:
		skull=pivot(chest,Vector3(0,0.91,0.04))
		link(chest,Vector3.ZERO,Vector3.UP*0.82,0.05,0.04,BONE)
		oval(chest,Vector3.UP*0.11,Vector3(0.21,0.105,0.12),BONE)
		for i in 5:
			var rib:=TorusMesh.new()
			rib.outer_radius=0.17+0.021*i
			rib.inner_radius=rib.outer_radius-0.036
			var band:=mesh(chest,rib,Vector3.UP*(0.33+i*0.079),BONE)
			band.scale.z=0.68
			band.rotation.x=-0.19
		oval(skull,Vector3.ZERO,Vector3(0.18,0.2,0.17),BONE)
		oval(skull,Vector3(0,-0.104,0.107),Vector3(0.115,0.076,0.087),BONE)
		oval(skull,Vector3(0,-0.184,0.091),Vector3(0.105,0.048,0.099),BONE)
		oval(skull,Vector3(0,-0.163,0.144),Vector3(0.1,0.027,0.063),DARK)
		for tooth in range(-2,3):
			oval(skull,Vector3(tooth*0.032,-0.15,0.207-tooth*tooth*0.006),Vector3(0.014,0.021,0.015),BONE)
		oval(skull,Vector3(0,0.106,-0.024),Vector3(0.202,0.152,0.213),STEEL)
		link(skull,Vector3(0,0.056,-0.024),Vector3(0,0.078,-0.024),0.219,0.218,TRIM)
		link(skull,Vector3(0,0.214,-0.024),Vector3(0,0.329,-0.024),0.071,0.008,TRIM)
		for x in [-1,1]:
			oval(skull,Vector3(x*0.078,-0.028,0.134),Vector3(0.069,0.065,0.044),DARK)
			oval(skull,Vector3(x*0.078,-0.034,0.172),Vector3.ONE*0.024,ice)
			var knee:=Vector3(x*0.164,-0.26,x*0.15+0.08)
			var ankle:=Vector3(x*0.18,-0.52,x*0.15)
			link(chest,Vector3(x*0.127,0.12,0),knee,0.058,0.039,BONE)
			link(chest,knee,ankle,0.045,0.03,BONE)
			oval(chest,knee,Vector3.ONE*0.062,TRIM)
			oval(chest,ankle+Vector3.BACK*0.065,Vector3(0.06,0.048,0.134),BONE)
			var arm:=weapon_arm if x==-1 else chest
			var elbow:=Vector3(x*0.34,0.31,0.03)
			var palm:=Vector3(x*0.31,0.38,0.34)
			link(arm,Vector3(x*0.246,0.64,0),elbow,0.044,0.036,BONE)
			link(arm,elbow,palm,0.037,0.041,BONE)
			oval(arm,Vector3(x*0.244,0.64,0),Vector3(0.117,0.08,0.13),STEEL)
			oval(arm,palm,Vector3.ONE*0.07,BONE)
			if x==-1:
				link(arm,palm-Vector3.UP*0.17,palm+Vector3.UP*0.58,0.022,0.027,LEATHER)
				oval(arm,palm+Vector3.UP*0.6,Vector3.ONE*0.13,TRIM)
				for j in 7:
					var spike:=Vector3(0,sin(j*TAU/7),cos(j*TAU/7))
					link(arm,palm+Vector3.UP*0.6,palm+Vector3.UP*0.6+spike*0.22,0.078,0,STEEL)
		return
	skull=pivot(chest,Vector3(0,-0.11 if spider else (0.01 if rat else 0.29),0.49))
	oval(chest,Vector3(0,0,-0.116),Vector3(0.305,0.32,0.545),fur)
	oval(chest,Vector3(0,-0.057,0.194),Vector3(0.268,0.303,0.325),blaze)
	oval(skull,Vector3.ZERO,Vector3(0.244,0.229,0.264),fur)
	for x in [-1,1]:
		if spider:
			for i in 4:
				var dz:float=i*0.21-0.33
				var bend:=Vector3(x*(0.65+0.1*sin(i)),0.2+0.21*cos(i),dz*1.7)
				link(chest,Vector3(x*0.13,-0.11,dz),bend,0.059,0.037,fur)
				oval(chest,bend,Vector3.ONE*0.057,TRIM)
				link(chest,bend,Vector3(x*0.89,-0.58,dz*2.55),0.047,0.004,blaze)
				oval(skull,Vector3(x*(0.065+i*0.04),0.074-i*0.04,0.249-i*0.025),Vector3.ONE*0.037,ice)
			link(skull,Vector3(x*0.125,-0.05,0.16),Vector3(x*0.08,-0.32,0.23),0.054,0,BONE)
			continue
		for side in [-1,1]:
			var knee:=Vector3(x*0.224,-0.29,side*0.255+x*0.098)
			var paw:=Vector3(x*0.226,-0.518,side*0.35+x*0.098)
			link(chest,Vector3(x*0.15,0,side*0.252),knee,0.156,0.068,fur)
			link(chest,knee,paw,0.066,0.043,blaze)
			oval(chest,paw,Vector3(0.083,0.06,0.122),blaze)
		if rat:oval(skull,Vector3(x*0.209,0.17,-0.03),Vector3(0.11,0.141,0.034),blaze)
		else:
			link(skull,Vector3(x*0.131,0.115,0),Vector3(x*0.206,0.413,-0.088),0.118,0,fur)
			for i in 5:
				link(skull,Vector3(x*0.154,0,-0.025),Vector3(x*0.29,-0.34+0.12*i,-0.28),0.113,0,blaze)
		oval(skull,Vector3(x*0.16,0.044,0.166),Vector3.ONE*0.051,0xff4116 if rat else ice)
		link(skull,Vector3(x*0.084,-0.102,0.31),Vector3(x*0.069,-0.237,0.331),0.029,0.003,BONE)
	if spider:
		oval(chest,Vector3(0,0.22,-0.212),Vector3(0.167,0.126,0.289),ice)
	else:
		oval(skull,Vector3(0,-0.061,0.219),Vector3(0.145,0.105,0.203),blaze)
		oval(skull,Vector3(0,0,0.406),Vector3(0.083,0.055,0.057),DARK)
		link(chest,Vector3(0,0,-0.47),Vector3(0,0.11,-0.96),0.046 if rat else 0.142,0.033,blaze)
		if rat:link(chest,Vector3(0,0.11,-0.96),Vector3(0.32,0.32,-1.24),0.034,0.002,blaze)

func thrust():
	var swing:=create_tween()
	swing.tween_property(self,"reach",1.0,0.12)
	swing.tween_property(self,"reach",0.0,0.22)

func _process(dt:float):
	if not visible or not chest:return
	phase+=dt*3.6
	chest.position.y=0.58+sin(phase)*0.019
	skull.rotation.x=0.091+sin(phase*0.51)*0.057
	skull.rotation.y=0.21+sin(phase*0.73)*0.14
	weapon_arm.rotation.x=sin(phase)*0.09+reach*0.77
	weapon_arm.position.z=reach*0.28
	chest.rotation.x=reach*0.18
func citizen(key:String):
	var palette:=["fighter","wizard","alyssa","orinda","regis","alley_rogue","hero_barbarian","hero_bell_knight","hero_ranger","hero_psion","hero_bard","local0","local1","local2","local3","local4","local5","pip","npc_bram","npc_vex","npc_martha"]
	var k:=maxi(palette.find(key),0)
	var coat:int=CLOTH[k%CLOTH.size()]
	var skin:int=[0xcf905f,0xdba378,0x925832,0x9e603b,0xf2bb91][k%5]
	var hair:int=[DARK,0x75513b,0x9a4525,0xd6a354,0xb8a699][k%5]
	for s in [-1.0,1.0]:
		var foot:=Vector3(0.155*s,0.13,0)
		oval(self,foot,Vector3(0.148,0.12,0.19),LEATHER)
		link(self,foot,foot+Vector3.UP*0.52,0.115,0.136,0x463645)
		link(self,Vector3(s*0.28,1.03,0),Vector3(s*0.39,0.736,0.164),0.13,0.082,coat)
		oval(self,Vector3(s*0.39,0.714,0.18),Vector3.ONE*0.093,skin)
	link(self,Vector3.UP*0.48,Vector3.UP*1.135,0.36,0.311,coat)
	link(self,Vector3.UP*0.69,Vector3.UP*0.787,0.36,0.344,LEATHER)
	oval(self,Vector3(0,0.73,0.344),Vector3(0.076,0.064,0.033),TRIM)
	oval(self,Vector3.UP*1.44,Vector3(0.38,0.387,0.344),skin)
	oval(self,Vector3(0,1.613,-0.055),Vector3(0.402,0.29,0.366),hair)
	for s in [-1.0,1.0]:
		oval(self,Vector3(s*0.15,1.434,0.304),Vector3(0.059,0.074,0.045),DARK)
		oval(self,Vector3(s*0.14,1.46,0.348),Vector3.ONE*0.013,BONE)
		link(self,Vector3(s*0.075,1.51,0.347),Vector3(s*0.23,1.56,0.282),0.022,0.024,hair)
	link(self,Vector3(-0.08,1.28,0.3),Vector3(0.08,1.28,0.3),0.011,0.011,DARK)
	if k in [1,3,5,8,11]:
		link(self,Vector3.UP*1.69,Vector3.UP*1.77,0.47,0.46,coat)
		link(self,Vector3.UP*1.76,Vector3.UP*2.04,0.34,0.095,coat)
		link(self,Vector3.UP*1.76,Vector3.UP*1.798,0.35,0.335,TRIM)
	if k>=5:scale=Vector3.ONE*0.87
