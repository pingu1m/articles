import os
base = os.path.dirname(os.path.abspath(__file__))
for f in ["src/basics.rs", "src/task.rs", "src/parser.rs", "run_checks.sh"]:
    p = os.path.join(base, f)
    if os.path.exists(p):
        os.remove(p)
        print(f"Removed {p}")
