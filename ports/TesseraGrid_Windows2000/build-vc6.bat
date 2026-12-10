@echo off
rem Run with cmd /c from a Visual C++ 6.0 command prompt.
if not exist build mkdir build
cl /nologo /MT /W3 /O2 /Febuild\classic-test.exe /Fobuild\ classic.c analysis.c history.c classic_test.c
if errorlevel 1 exit 1
build\classic-test.exe
if errorlevel 1 exit 1
cl /nologo /MT /W3 /O2 /Febuild\TesseraGrid2000.exe /Fobuild\ main.c classic.c analysis.c history.c /link /subsystem:windows,5.0 user32.lib gdi32.lib comdlg32.lib
if errorlevel 1 exit 1
cl /nologo /MT /W3 /O2 /Febuild\tessera-cli.exe /Fobuild\ classic.c analysis.c cli.c
exit %errorlevel%
