https://stackoverflow.com/questions/5917249/git-symbolic-links-in-windows

git config --global core.symlinks true


run command as admin


```
C:\Windows\System32>cd C:\Users\russj\dev\godot-tetris\.github\workflows
mklink opencode-implement-checkers-apk.yml ..\..\workflows\opencode-implement-checkers-apk.yml
```


 ln -s workflows/opencode-implement-checkers-apk.yml .github/workflows/opencode-implement-checkers-apk.yml