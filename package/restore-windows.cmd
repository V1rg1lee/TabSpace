@echo off
rem Puts every window managed by TabSpace back in its place, and quits TabSpace if it runs.
"%~dp0tabspace.exe" restore
echo.
echo Done. This window can be closed.
pause
