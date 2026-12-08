@echo off
rem Pede permissao de administrador e roda o script ao lado.
powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process powershell -Verb RunAs -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File ""%~dp0modo-normal.ps1""'"
