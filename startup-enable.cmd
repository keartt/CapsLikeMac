@echo off
setlocal
set "app=%~dp0win-caps-mac.exe"
if not exist "%app%" (
    echo Place this script next to win-caps-mac.exe.
    pause
    exit /b 1
)
reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v WinCapsMac /t REG_SZ /d "\"%app%\"" /f || (
    pause
    exit /b 1
)
start "" "%app%"
