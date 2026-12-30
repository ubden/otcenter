@echo off
rem OTCenter kurulmadan calisir. Veriler bu klasorde, "data" altinda durur.
rem Bu bilgisayarda OTCenter hizmeti kuruluysa pencere onu acar, buradaki verileri degil.
rem OTCenter without installation. The data stays in this folder, below "data".
rem If the OTCenter service is installed here, the window shows that one and not this data.
start "" "%~dp0otcenter-desktop.exe" --data "%~dp0data"
