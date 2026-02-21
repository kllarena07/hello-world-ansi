# Terminal Hello World ANSI

## ✍ About

Sometime ago, I was speaking with a fellow V1 member ([Dylan Li](https://www.linkedin.com/in/lidylan/)) about my [ssh portfolio](https://github.com/kllarena07/krayon.dev) and how it worked under the hood.

So, when I finally had time, whipped up this quick little demo to help explain how it works from a 5000 foot view, specifically the rendering part.

## 🤔 The How

Here's a couple of things you need to know first:
1. the terminal emulator runs (and when I say runs, whatever is displayed is dictated by) [ANSI escape codes](https://en.wikipedia.org/wiki/ANSI_escape_code#Control_Sequence_Introducer_commands).
2. when ran in the terminal, SSH transports text through a secure channel between two machines. I say "when ran in the terminal" because SSH can also be used for forwarding more than text like GUI information, network packets, and files (see: [SFTP](https://en.wikipedia.org/wiki/SSH_File_Transfer_Protocol))

Armed with this knowledge, you may have pieced together how you can serve terminal user interfaces over SSH: by sending ANSI escape codes over SSH to a remote client.

The remote terminal then receives those codes, interprets them, and renders the UI as if the program were running locally.

While this program doesn't implement an SSH server, you can observe how simply printing ANSI escape codes to the terminal affects the terminal state. See the demo below if you don't want to run the program yourself.

## 💻 Demo
![demo](https://github.com/user-attachments/assets/f1b5f942-4f52-4c27-9455-5a481513084c)

I hope this helps for anyone else that is curious!

_Made with ❤️ by [krayondev](https://x.com/krayondev)_
