import pyegui


def update_func(ctx: pyegui.Context) -> None:
    # `heading` expects a str, not an int.
    pyegui.heading(123)


pyegui.run_native("Invalid app", update_func)
