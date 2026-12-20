from pyegui import *

is_showing_menu = Bool(False)
learning_status = Str("Idle")

def menu():
    heading("Menu")
    label("This is a submenu which can be closed by clicking 'close' button")
    label("The menu can contain any widget for example:")
    spinner()
    progress(0.7)
    separator()
    if button("close").clicked:
        is_showing_menu.value = False

def learn_more():
    label("This is an example of how to use Response class")

def update_func(ctx):
  title = heading("Hello, World!")
  btn = button("Hover me")

  btn.on_hover_text("Double click to open submenu")

  if is_showing_menu.value:
      title.show_tooltip_ui(menu)

  if btn.double_clicked:
      is_showing_menu.value = True

  # learn more
  separator()
  label(f"Status: {learning_status.value}")
  faq = collapsing("Learn more", learn_more)

  faq.header_response.on_hover_text("Click to learn more")

  if (
      faq.fully_open
      and faq.body_response is not None
      and faq.body_response.contains_pointer
  ):
    learning_status.value = "Learning"
  else:
    learning_status.value = "Idle"

if __name__ == "__main__":
  run_native("Hello World App", update_func)

