import pyegui


def update_func(ctx: pyegui.Context) -> None:
    text = pyegui.Str("")
    pyegui.text_edit_singleline(text, hint_text="hint")
    pyegui.text_edit_multiline(text, hint_text="hint")
    pyegui.image("file://icon.png", max_height=50, max_width=50)


if __name__ == "__main__":
    pyegui.run_native(
        "kwargs",
        update_func,
        inner_height=900,
        inner_width=500,
        min_inner_height=100,
        min_inner_width=100,
        max_inner_height=1200,
        max_inner_width=1200,
        fullscreen=False,
        maximized=False,
        resizable=True,
        transparent=False,
        icon_path="icon.png",
    )
