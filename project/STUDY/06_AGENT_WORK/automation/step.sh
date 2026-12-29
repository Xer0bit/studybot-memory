#!/bin/bash
# usage: step.sh <lecture-folder-name> <item-title> <open|mark>
# Goes to the course outline, expands Course content, Lectures and the folder, then runs the op on the item.
cd /home/xer0bit/Desktop/StudyBot/knowledge/remote
send() { echo "$1" > cmd.json; sleep "$2"; }
send '{"op": "goto", "url": "https://bb.uhasselt.be/ultra/courses/_21354_1/outline"}' 14
send '{"op": "click", "text": "Course content"}' 4
send '{"op": "click", "text": "Lectures"}' 4
send "{\"op\": \"click\", \"text\": \"$1\"}" 5
send "{\"op\": \"$3\", \"title\": \"$2\"}" 12
tail -1 controller.log | awk -F' -> ' '{print $2}' | cut -c1-220
