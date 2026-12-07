@echo off
title Hexforge Desktop
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0rust-app\native-run.ps1" %*
