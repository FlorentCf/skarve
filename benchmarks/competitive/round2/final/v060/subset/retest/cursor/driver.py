"""Call exactly the same clocks, readers and oracles with the replacement object."""
import runpy
from revision import RETEST

if __name__=="__main__":
    runpy.run_path(str(RETEST/"driver.py"),run_name="__main__")
