extends Control

const GOLD:=Color("e4ba74")
const LIGHT:=Color("fff0c6")
const DARK:=Color("120f17")
const BRASS:=Color("886038")
const BLUE:=Color("84d7dc")
var motif:=""
var amount:=1.0
var hue:=GOLD
var font:Font
var caption:=""
var figure:Texture2D
var seed_value:=78

func line(a:Vector2,b:Vector2,c:Color,w:=1.0):
	draw_line(a,b,c,w,true)

func poly(points:Array,c:Color):
	draw_colored_polygon(PackedVector2Array(points),c)

func ring(p:Vector2,r:float,c:Color,w:=1.0):
	draw_arc(p,r,0,TAU,72,c,w,true)

func gem(p:Vector2,r:float,c:Color):
	var a:=Vector2.UP*r
	var b:=Vector2.RIGHT*r*0.76
	poly([p+a,p+b,p-a,p-b],c)
	poly([p+a,p-b,p],LIGHT)
	poly([p-a,p+b,p],BRASS)

func filigree(p:Vector2,dir:float):
	for i in 3:
		var root:=p+Vector2(dir*(9+12*i),0)
		var tip:=root+Vector2(dir*(16-2*i),-9+i*2)
		poly([root,tip,root+Vector2(dir*5,-1)],GOLD)
		line(root,root+Vector2(dir*10,6-i),BRASS)
	gem(p,5,GOLD)

func frame(paper:bool):
	var w:=size.x
	var h:=size.y
	var rng:=RandomNumberGenerator.new()
	rng.seed=seed_value
	var base:=Color("ead4a6") if paper else Color("101820")
	var edge:=Color("7d4b27") if paper else BRASS
	var shine:=Color("865928") if paper else GOLD
	draw_rect(Rect2(-4,-4,w+8,h+8),Color("060913d9"))
	for i in 48:
		var y:=h*i/48.0
		draw_rect(Rect2(0,y,w,h/48+1),base.lightened(0.05*(1.0-i/48.0)).darkened(0.085*absf(1.0-i/24.0)))
	for i in int(w*h/96):
		var p:=Vector2(rng.randf()*w,rng.randf()*h)
		line(p,p+Vector2(rng.randf_range(0.4,3.0),0.44),Color(0.4,0.23,0.1,0.10) if paper else Color(1,0.84,0.65,0.034))
	draw_rect(Rect2(0,0,w,h),edge,false,3.0)
	draw_rect(Rect2(3,3,w-6,h-6),shine,false,1.2)
	draw_rect(Rect2(9,9,w-18,h-18),edge,false,1.0)
	for dx in [-1,1]:
		for dy in [-1,1]:
			var o:=Vector2(12 if dx==1 else w-12,12 if dy==1 else h-12)
			for s in [1,2,3]:
				line(o+Vector2(0,dy*9*s),o+Vector2(dx*9*s,0),shine,1.1)
			gem(o,5.7,shine)
	for x in [w*0.5]:
		for y in [5,h-5]:
			gem(Vector2(x,y),6,shine)

func glyph():
	var p:=size/2
	var scale_unit:=minf(size.x,size.y)/32
	draw_set_transform(p,0,Vector2.ONE*scale_unit)
	var o:=Vector2.ZERO
	match motif:
		"heat","power":
			poly([Vector2(-3,-15),Vector2(6,-7),Vector2(6,-1),Vector2(10,-6),Vector2(11,6),Vector2(5,12),Vector2(-5,12),Vector2(-11,5),Vector2(-9,-7),Vector2(-5,-2)],hue)
			poly([Vector2(-4,10),Vector2(0,-4),Vector2(6,7),Vector2(2,12)],LIGHT)
		"food":
			draw_set_transform(p,-0.76,Vector2(1.18,0.67)*scale_unit)
			draw_circle(o,12,hue,true,-1,true)
			for i in [-6,0,6]:line(Vector2(i-2,-8),Vector2(i+1,1),BRASS,2.1)
		"water":
			poly([Vector2(0,-15),Vector2(-9,1),Vector2(9,1)],BLUE)
			draw_circle(Vector2(0,3),9,BLUE,true,-1,true)
			line(Vector2(-5,1),Vector2(-5,6),LIGHT,1.7)
		"silver":
			for i in 3:
				var c:=Vector2(i*4-4,4-i*4)
				draw_circle(c,9,Color("73929c"))
				ring(c,8,LIGHT,1.5)
				gem(c,4,Color("d8e8ee"))
		"bell":
			draw_circle(Vector2(0,-10),3,hue)
			draw_circle(Vector2(0,10),3,hue)
			poly([Vector2(-12,7),Vector2(-8,2),Vector2(-6,-7),Vector2(0,-10),Vector2(6,-7),Vector2(8,2),Vector2(12,7)],hue)
			line(Vector2(-11,7),Vector2(11,7),LIGHT,2.0)
		"journal":
			draw_rect(Rect2(-11,-13,21,26),hue)
			draw_rect(Rect2(-6,-11,14,22),BRASS)
			line(Vector2(-8,-12),Vector2(-8,12),DARK,1.5)
			gem(Vector2(1,-2),5,LIGHT)
			poly([Vector2(-2,7),Vector2(4,7),Vector2(4,15),Vector2(1,12),Vector2(-2,15)],BLUE)
		"map":
			for i in 3:
				var x:=i*9-13
				var y:=absi(i-1)*4-12
				poly([Vector2(x,y),Vector2(x+9,-20-y),Vector2(x+9,-1-y),Vector2(x,y+19)],hue.darkened(0.3 if i==1 else 0))
			line(Vector2(-9,4),Vector2(9,-4),BRASS,1.7)
		"pause":
			for y in [-7,0,7]:
				line(Vector2(-10,y),Vector2(10,y),hue,2.1)
				gem(Vector2(0,y),3,LIGHT)
		"guard":
			poly([Vector2(0,-13),Vector2(12,-9),Vector2(9,6),Vector2(0,14),Vector2(-9,6),Vector2(-12,-9)],hue)
			poly([Vector2(0,-9),Vector2(8,-6),Vector2(6,4),Vector2(0,10)],BRASS)
		"attack":
			line(Vector2(-11,11),Vector2(8,-8),hue,3.8)
			line(Vector2(-12,1),Vector2(-1,12),LIGHT,3)
			poly([Vector2(-4,0),Vector2(12,-12),Vector2(0,4)],LIGHT)
		"rally":
			for i in 4:
				line(o,Vector2.UP.rotated(i*PI*0.5)*11,hue,4.5)
		"retreat","left","right","forward","back":
			var t:float={"left":-1,"retreat":-1,"right":1,"forward":0,"back":2}[motif]
			draw_set_transform(p,t*PI*0.5,Vector2.ONE*scale_unit)
			poly([Vector2(0,-11),Vector2(-13,4),Vector2(0,-1),Vector2(13,4)],hue)
			poly([Vector2(0,-11),Vector2(0,-1),Vector2(13,4)],BRASS)
		_:gem(o,11,hue)

func _draw():
	var p:=size/2
	match motif:
		"frame","paper":frame(motif=="paper")
		"rail":
			line(Vector2(0,p.y),Vector2(size.x,p.y),BRASS)
			filigree(p,1)
			filigree(p,-1)
		"mist":
			for i in 60:
				var a:=float(i)/60
				draw_rect(Rect2(0,i*2,size.x,2),Color(0.013,0.021,0.034,0.84*pow(1-a,2)))
				draw_rect(Rect2(0,size.y-i*2-2,size.x,2),Color(0.013,0.021,0.034,0.91*pow(1-a,2)))
			if amount<0.38:
				var rng:=RandomNumberGenerator.new()
				rng.seed=787
				for n in int((0.39-amount)*470):
					var start:=Vector2(0 if n%2==0 else size.x,rng.randf()*size.y)
					var d:=Vector2(1 if n%2==0 else -1,rng.randf_range(-2,2))
					var tip:=start+d*rng.randf_range(8,90)
					line(start,tip,Color("94d9ff51"),1.7)
					for j in range(1,6):
						var mid:=start.lerp(tip,j/6.0)
						line(mid,mid+d.rotated(0.78)*7,Color("bbecff65"))
		"compass":
			line(p-Vector2(138,0),p+Vector2(138,0),BRASS,2)
			for s in [-1,1]:
				filigree(p+Vector2(s*134,0),-s)
				for i in 8:line(p+Vector2(s*(34+i*10),0),p+Vector2(s*(34+i*10),-5-i%3*2),GOLD)
			draw_circle(p,29,DARK,true,-1,true)
			ring(p,29,GOLD,2)
			ring(p,24,BRASS)
			gem(p+Vector2(0,26),5,LIGHT)
			gem(p-Vector2(0,27),6,BLUE)
			draw_string(font,p+Vector2(-21,8),caption,HORIZONTAL_ALIGNMENT_CENTER,42,23,LIGHT)
		"portrait":
			draw_circle(p,41,DARK,true,-1,true)
			if figure:
				var xy:=PackedVector2Array()
				var uv:=PackedVector2Array()
				for i in 56:
					var v:=Vector2.RIGHT.rotated(TAU*i/56)
					xy.append(p+v*36)
					uv.append(Vector2.ONE*0.5+v*0.5)
				draw_polygon(xy,PackedColorArray([Color.WHITE]),uv,figure)
			else:gem(p,21,GOLD)
			ring(p,38,BRASS,3)
			ring(p,41,GOLD,1)
			draw_arc(p,38,-PI*0.5,TAU*amount-PI*0.5,56,hue,3.5,true)
			gem(p+Vector2(0,39),6,LIGHT)
		_:glyph()
