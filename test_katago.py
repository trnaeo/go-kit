import subprocess
import time

def test():
    p = subprocess.Popen(['katago', 'gtp'], 
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    
    commands = [
        "boardsize 9\n",
        "komi 2.5\n",
        "clear_board\n",
        "play B E5\n",
        "kata-analyze W 10\n",
    ]
    
    for cmd in commands:
        p.stdin.write(cmd)
        p.stdin.flush()
        time.sleep(0.1)

    out = []
    start = time.time()
    while time.time() - start < 2:
        line = p.stdout.readline()
        if not line:
            break
        out.append(line.strip())
        if "rootInfo" in line:
            break
            
    p.kill()
    for line in out:
        print(line)

test()
