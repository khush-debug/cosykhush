#!/bin/zsh
# Copies site/ (including the room) into room-deploy/ and ships it to the separate Vercel project "khush-room".
# The main khush project is NOT touched by this script.
set -e
cd "$(dirname "$0")"
rsync -a --delete --exclude .vercel --exclude node_modules --exclude '.env*' --exclude dev --exclude '*.md' --exclude .vercelignore \
  --exclude 'room/*.v3.*' --exclude 'room/room.v3.js' --exclude 'room/Warm Retro Computer Room at Dusk.png' site/ room-deploy/
cd room-deploy
vercel deploy --prod --yes
