@echo off
title Hexforge Nativo (egui)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0rust-app\native-run.ps1" %*
