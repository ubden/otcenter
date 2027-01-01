#!/bin/sh
# Every virtual device of the demo plant has an address of its own on this computer. Windows and
# Linux answer on all of 127.0.0.0/8, a Mac only on the addresses that somebody has added.
# Nothing outside this computer reaches them. They are gone after a restart.
i=1
while [ "$i" -le 62 ]; do
  /sbin/ifconfig lo0 alias "127.77.0.$i" netmask 255.255.255.255
  i=$((i + 1))
done
