from pyegui import *

def update_func(ctx: Context) -> None:
    with Layout(LayoutType.HorizontalCentered):
        heading("I'm horizontal")

if __name__ == "__main__":
    run_native("Hello World App", update_func)
