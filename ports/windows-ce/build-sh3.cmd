@echo off
rem Run from a Windows CE 2.0 Handheld PC SH3 SDK command prompt.
rem Set CE_CC to the SDK's SH3 C compiler if its name is not shcl.exe.
if "%CE_CC%"=="" set CE_CC=shcl.exe
if not exist build mkdir build
"%CE_CC%" /nologo /W3 /O2 /c /DUNICODE /D_UNICODE /DSHx /DSH3 /D_SH3_ /DUNDER_CE=200 /D_WIN32_WCE=200 /Fobuild\ src\life.c src\main.c
if errorlevel 1 exit /b 1
link.exe /nologo /machine:SH3 /subsystem:windowsce,2.00 /entry:WinMainCRTStartup /out:build\TesseraGrid.exe build\life.obj build\main.obj coredll.lib
if errorlevel 1 exit /b 1
echo Built build\TesseraGrid.exe - verify PE headers and test on device.
