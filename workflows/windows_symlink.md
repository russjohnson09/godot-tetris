https://stackoverflow.com/questions/5917249/git-symbolic-links-in-windows

git config --global core.symlinks true


run command as admin


```
C:\Windows\System32>cd C:\Users\russj\dev\godot-tetris\.github\workflows
mklink opencode-implement-checkers-apk.yml ..\..\workflows\opencode-implement-checkers-apk.yml
```


 ln -s workflows/opencode-implement-checkers-apk.yml .github/workflows/opencode-implement-checkers-apk.yml


  Check failure on line 1 in .github/workflows/opencode-implement-checkers-apk.yml


GitHub Actions
/ .github/workflows/opencode-implement-checkers-apk.yml
Invalid workflow file

(Line: 1, Col: 1): Unexpected value '../../workflows/opencode-implement-checkers-apk.yml'

I'll maybe try this again later on ubuntu but I think the result will be the same. I don't think it will follow links.