extends RefCounted

# Reuse a single carved facade per glass palette. Local +Z faces the street.
static var facades:Dictionary={}
static var arcade:ArrayMesh
var surface:=SurfaceTool.new()
var enamel:=false
var mesh:=ArrayMesh.new()

func begin(glass:=false):
	enamel=glass
	surface=SurfaceTool.new()
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	var mat:=StandardMaterial3D.new()
	mat.vertex_color_use_as_albedo=true
	mat.vertex_color_is_srgb=true
	mat.cull_mode=BaseMaterial3D.CULL_DISABLED
	mat.roughness=.76
	if glass:mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	surface.set_material(mat)

func finish():
	surface.generate_normals()
	surface.index()
	surface.commit(mesh)

func quad(a:Vector3,b:Vector3,c:Vector3,d:Vector3,col:Color):
	for v:Vector3 in [a,b,c,c,d,a]:
		surface.set_color(col)
		surface.add_vertex(v)

func beam(a:Vector3,b:Vector3,r:float,s:float,col:Color,sides:=9):
	var dir:=(b-a).normalized()
	var u:=dir.cross(Vector3.BACK if absf(dir.z)<.96 else Vector3.UP).normalized()
	var v:=dir.cross(u)
	for k in sides:
		var t:=TAU*k/sides
		var f:=u*cos(t)+v*sin(t)
		var g:=u*cos(t+TAU/sides)+v*sin(t+TAU/sides)
		quad(a+r*f,b+s*f,b+s*g,a+r*g,col)

func ring(p:Vector3,rx:float,ry:float,r:float,col:Color,half:=false):
	for k in (24 if half else 48):
		var a:=k*PI/24.0
		var b:=a+PI/24
		beam(p+Vector3(rx*cos(a),ry*sin(a),0),p+Vector3(rx*cos(b),ry*sin(b),0),r,r,col,6)

func facade(key:int)->ArrayMesh:
	if facades.has(key):return facades[key]
	begin()
	var sand:=Color("b48963")
	var oak:=Color("572e24")
	var brass:=Color("ebad54")
	for x in [-2.32,0.0,2.32]:
		beam(Vector3(x,0,.16),Vector3(x,3.9,.16),.15,.115,oak,8)
		for h in [.24,.34,2.92,3.05,3.22]:
			beam(Vector3(x,h,.16),Vector3(x,h+.075,.16),.18,.169,sand if h!=3.05 else brass)
	beam(Vector3(-2.49,3.68,.22),Vector3(2.49,3.68,.22),.18,.18,oak)
	for side in [-1.0,1.0]:
		var p:=Vector3(1.23*side,2.13,.235)
		for n in 4:
			var w:=.51+n*.074
			var col:Color=[Color("311e29"),brass,sand,Color("6f4a39")][n]
			var center:=p+Vector3.BACK*(.07*sin(n*PI/3))
			var r:=.026 if n==1 else .064
			ring(center,w,w+.24,r,col,true)
			for signum in [-1,1]:
				var a:=center+Vector3(w*signum,0,0)
				beam(a-Vector3.UP*1.22,a,r,r,col)
		for j in 3:
			var q:=p+Vector3(0,-1.21-j*.076,.057)
			beam(q-Vector3.RIGHT*.85,q+Vector3.RIGHT*.85,.084,.084,sand if j!=1 else oak)
		beam(Vector3(side*2.34,2.82,.22),Vector3(side*1.65,3.71,.22),.074,.101,oak)
		var rose:=p+Vector3(0,.14,.087)
		ring(rose,.325,.325,.026,brass)
		for j in 6:
			var t:=j*PI/3
			ring(rose+Vector3(sin(t),cos(t),0)*.196,.114,.114,.017,Color("402731"))
		ring(rose,.086,.086,.023,brass)
		for h in [-.28,-.73,-1.15]:
			beam(p+Vector3(-.48,h,.047),p+Vector3(.48,h,.047),.022,.022,Color("33232c"))
	for j in 8:
		for k in 12:
			var a:=Vector3(k*.42-2.52,3.76+j*.24,.66-j*.276)
			var b:=a+Vector3(.417,0,0)
			var ridge:=Vector3(0,.304,-.34)
			var slate:=Color("423048").lightened(.031*((j*17+k*7+key)%5))
			quad(a,b,b+ridge,a+ridge,slate)
			quad(a,a-Vector3.UP*.061,b-Vector3.UP*.061,b,slate.darkened(.38))
	finish()
	begin(true)
	for side in [-1,1]:
		var p:=Vector3(1.23*side,2.13,.215)
		var jewel:Color=[Color("cf4928"),Color("129392"),Color("805386")][key]
		for k in 8:
			var x:=k*.125-.5
			var top:=.74*sqrt(maxf(0,1-4*x*x))
			var end:=.74*sqrt(maxf(0,1-4*(x+.125)*(x+.125)))
			for j in 10:
				var h:=-1.21+.21*j
				if h>=maxf(top,end):continue
				var hue:=jewel if k in [0,7] or (j+k)%6==0 else Color("ffb646")
				var a:=p+Vector3(x+.01,minf(h,top),0)
				var b:=p+Vector3(x+.115,minf(h,end),0)
				quad(a,b,p+Vector3(x+.115,minf(h+.192,end),0),p+Vector3(x+.01,minf(h+.192,top),0),hue.lightened(.074*((j*11+k*17)%5)))
	finish()
	facades[key]=mesh
	return mesh

func arch()->ArrayMesh:
	if arcade:return arcade
	begin()
	var bronze:=Color("9c693c")
	var rock:=Color("685555")
	for side in [-1.0,1.0]:
		var base:=Vector3(2.31*side,0,0)
		for k in 7:
			var a:=TAU*k/7
			var off:=base+Vector3(.171*cos(a),0,.171*sin(a))
			beam(off,off+Vector3.UP*2.52,.102,.091,rock)
		for h in [0.0,.17,.25,2.24,2.35,2.5]:
			beam(base+Vector3.UP*h,base+Vector3.UP*(h+.128),.336,.31,bronze if h in [.17,2.35] else rock.lightened(.22))
		ring(Vector3(0,2.48,side*.19),2.26,1.33,.09,rock.lightened(.16),true)
		ring(Vector3(0,2.48,side*.19),2.14,1.20,.031,bronze,true)
	ring(Vector3(0,2.48,0),2.31,1.39,.241,rock,true)
	finish()
	arcade=mesh
	return mesh

func awning(tint:Color)->ArrayMesh:
	begin()
	for stripe in 11:
		var fabric:=tint if stripe%2==0 else Color("eed19e")
		for k in 8:
			var v:=k/8.0
			var x:=-1.3475+.245*(stripe+v)
			var a:=Vector3(x,2.69+.028*sin(PI*v),.58)
			var b:=Vector3(x+.245/8,2.69+.028*sin(PI*(v+.125)),.58)
			var c:=Vector3(a.x,2.57-.092*sin(PI*v),.58)
			var d:=Vector3(b.x,2.57-.092*sin(PI*(v+.125)),.58)
			quad(a,b,d,c,fabric)
			beam(c,d,.014,.014,Color("ebb75b"),5)
			for j in 10:
				var t:=j/10.0
				var u:=t+.10
				var start:=Vector3(0,.53*t*t,-1.83*t)
				var end:=Vector3(0,.53*u*u,-1.83*u)
				quad(a+start,a+end,b+end,b+start,fabric)
	finish()
	return mesh
