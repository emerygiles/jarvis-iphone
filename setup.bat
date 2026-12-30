@echo off
rem Sets up Hey Phone from Windows. Double-click it. Everything stays in this folder, except Python itself.
chcp 65001 >nul
cd /d "%~dp0"
set PYTHONUTF8=1
if exist env\Scripts\python.exe goto ready
py -3.12 --version >nul 2>&1
if not errorlevel 1 goto make
echo Python 3.12 is needed. Installing it with winget...
winget install -e --id Python.Python.3.12
echo.
echo If that worked, close this window and open setup.bat again.
pause
exit /b 1
:make
py -3.12 -m venv env || goto failed
:ready
env\Scripts\python -m pip install -q --disable-pip-version-check -r voice\requirements.txt || goto failed
if exist voice\ai.txt goto run
copy voice\ai.example.txt voice\ai.txt >nul
echo Put your AI key in the file that opens, save it and close it. Without a key only simple commands work.
notepad voice\ai.txt
:run
env\Scripts\python voice\setup_phone.py %* || goto failed
pause
exit /b 0
:failed
echo.
echo Setup stopped. The lines above say why. You can run it again; finished steps are skipped.
pause
exit /b 1
