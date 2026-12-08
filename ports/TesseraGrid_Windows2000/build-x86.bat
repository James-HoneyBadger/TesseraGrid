@echo off
setlocal
rem Microsoft Visual C++ 6.0, Windows 2000 x86, no CE compiler.
set "OUT=%SystemDrive%\Development\TesseraGridClassic"
if not exist "%OUT%" mkdir "%OUT%"
if not exist "%OUT%" goto failed
if exist "%ProgramFiles%\Microsoft Visual Studio\VC98\Bin\VCVARS32.BAT" call "%ProgramFiles%\Microsoft Visual Studio\VC98\Bin\VCVARS32.BAT"
cd /d "%OUT%"
if errorlevel 1 goto failed
cl /nologo /O2 /W3 /MT /DWIN32 /D_WINDOWS "%~dp0main.c" "%~dp0classic.c" "%~dp0analysis.c" "%~dp0history.c" /link /SUBSYSTEM:WINDOWS,5.00 /MACHINE:I386 /OUT:TesseraGridClassic.exe kernel32.lib user32.lib gdi32.lib comdlg32.lib
if errorlevel 1 goto failed
echo.
echo Build complete: %OUT%\TesseraGridClassic.exe
echo Open that executable to run the native desktop edition.
pause
endlocal
exit /b 0
:failed
echo Build failed. Check the compiler output above.
pause
endlocal
exit /b 1
