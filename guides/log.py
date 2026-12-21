from pyegui import *
import logging

FORMAT: str = '%(levelname)s %(name)s %(asctime)-15s %(filename)s:%(lineno)d %(message)s'
logging.basicConfig(format=FORMAT)
logging.getLogger().setLevel(logging.DEBUG)

def update_func(_ctx: Context) -> None:
    heading("logging now")

if __name__ == "__main__":
    run_native("logging", update_func)
