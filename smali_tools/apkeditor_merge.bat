@echo off
setlocal enabledelayedexpansion

if "%~1"=="" (
    echo Usage: apkeditor ^<file.apks^>
    exit /b 1
)

rem 전체 인자를 받아서 작은따옴표/큰따옴표 제거
set "INPUT=%*"
set "INPUT=!INPUT:'=!"
set "INPUT=!INPUT:"=!"

rem 확장자 추출 (마지막 . 이후)
for %%F in ("!INPUT!") do (
    set "BASENAME=%%~nF"
    set "EXT=%%~xF"
)

if /i not "!EXT!"==".apks" (
    echo [Error] Input file must have .apks extension. ^(got: !EXT!^)
    exit /b 1
)

if not exist "!INPUT!" (
    echo [Error] File not found: !INPUT!
    exit /b 1
)

java -jar "C:\smali_tools\apkeditor_148.jar" m -i "!INPUT!" -o "!BASENAME!.apk"

endlocal