@echo off
title Hexforge - consumo de recursos
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0ver-recursos.ps1" -Watch
pause
