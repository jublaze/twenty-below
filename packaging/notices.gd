extends SceneTree

func _initialize():
	var file := FileAccess.open(OS.get_cmdline_user_args()[0],FileAccess.WRITE)
	file.store_line(Engine.get_license_text())
	file.store_line(JSON.stringify(Engine.get_copyright_info(),"  "))
	for license_name in Engine.get_license_info():
		file.store_line(license_name)
		file.store_line(Engine.get_license_info()[license_name])
	file.close()
	quit()
