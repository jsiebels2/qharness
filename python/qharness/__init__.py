from qharness._core import *
from qharness import _core

__version__ = _core.__version__ if hasattr(_core, "__version__") else "0.0.0"
