@echo off
set PYTHONPATH=D:\DSBot\DSBot-tmp\fluxdown-spike\py-ytdlp;%PYTHONPATH%
py -3 -m yt_dlp %*
