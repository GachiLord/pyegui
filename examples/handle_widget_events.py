from pyegui import *

is_showing_menu = Bool(False)

def menu():
    heading("Menu")
    label("This is a submenu which can be closed by clicking 'close' button")
    label("The menu can contain any widget for example:")
    spinner()
    progress(0.7)
    separator()
    if button("close").clicked:
        is_showing_menu.value = False

def update_func(ctx):
  title = heading("Hello, World!")
  btn = button("Hover me")

  btn.on_hover_text("Double click to open submenu")

  if is_showing_menu.value:
      title.show_tooltip_ui(menu)

  if btn.double_clicked:
      is_showing_menu.value = True


if __name__ == "__main__":
  run_native("Hello World App", update_func)

