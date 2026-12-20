from pyegui import *

def update_func(ctx: Context) -> None:
  heading("Hello, World!")

  if button("Click").clicked:
      scroll_to_cursor()

if __name__ == "__main__":
  run_native("Hello World App", update_func)
  
