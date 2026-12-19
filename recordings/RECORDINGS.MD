


# Windows
Must have docker desktop running. Run in powershell for the run to get the directory right.


```
docker build -f build-scripts/Dockerfile.record-video -t godot-tetris/record-video:example .
docker run --rm -v "$PWD/recordings:/out" godot-tetris/record-video:example
```