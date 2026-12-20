import pyegui


def update_func(ctx: pyegui.Context) -> None:
    text = pyegui.Str("")
    pyegui.text_edit_singleline(text, hint_text=123)
    pyegui.image("file://icon.png", max_height="50")


pyegui.run_native("Invalid app", update_func, inner_height="900", fullscreen="yes")
