# The Story Behind Proxy Bridge Manager

[中文版本](#中文版本)

## English Version

### A Favor for Family

I'm a freshman studying Computer Science. This project started because of my brother — well, not by blood, but as close as it gets. We grew up together like siblings. When he needs help, I never say no. It's always been like this.

He's been trying to win over a girl he likes. She studies Automation and uses a MacBook. He's on Windows. Neither of them knows much about computers.

### The Problem

One day, she needed to use a proxy inside an Ubuntu 20 VM running in Parallels Desktop on her Mac. The goal was to route traffic from the VM to a proxy client (FlClash) running on the macOS host. She had no idea how to set it up, so she asked my brother for help. Of course, he didn't know either. So the call came to me.

After some research and experimentation, I found that without enabling the virtual network adapter (using system proxy mode instead), she'd need to configure proxy settings separately for multiple programs — terminal, browser, apt, snap, git... each with its own method.

And the worst part? Every time the network changed or the VM restarted, she had to do it all over again — one by one.

### From Docs to Scripts to GUI

My first instinct was to write a detailed guide with all the commands and send it to her. But looking at the wall of terminal commands, I realized it was way too complicated for someone who barely uses the command line.

So I made a shell script. Better, but still not great — she'd have to open a terminal, navigate to the script, run it, and remember which options to use.

Then I thought: why not go all the way? A graphical application with simple toggle switches. Click to enable, click to disable. No terminal, no commands, no confusion.

### The GTK4 Surprise

I like trying new things, so I built the GUI with GTK4 — the latest and greatest. It looked modern, worked smoothly, and I was proud of it.

Then I found out her Ubuntu VM was version 20.04, which doesn't ship GTK4.

Sigh.

So I rebuilt the UI layer with GTK3 for her, and kept the GTK4 version as well. Now there are two versions — one for compatibility, one for the future.

### Why Rust?

I chose Rust for its safety and high performance. This tool modifies config files and calls system commands, and I didn't want it to crash or corrupt user settings. Combined with its excellent performance, the app starts instantly and responds smoothly.

### Why Open Source?

Honestly, I almost didn't publish this. The project felt too simple — just a wrapper around some shell commands and gsettings calls.

But then I thought: maybe someone else has the same problem. Maybe another student, or someone helping a friend, is stuck doing the same thing — configuring proxy settings one by one, every time they restart. If they find this project, it could save them some trouble.

So I decided to share it.

### The Outcome

I hope my brother gets his wish. And I hope this little program helps — not just with the proxy, but as something that brings them closer together. Maybe one day she'll look at this project on GitHub and smile, remembering how it all started.

Sometimes the best motivation for building something is simply wanting to help someone.

That's just how my brother and I are.

---

**Stud-MuYi** (木易同学)

---

## 中文版本

### 帮家人一个忙

我是一个大一的计算机专业学生。写这个程序的起因，是我异父异母的亲哥哥，从小一起长大，比亲的还亲。他找我帮忙，我从来没拒绝过。从小就这样。

他正在追求一个喜欢的女孩。女孩是自动化专业的，用的是 MacBook。他用的是 Windows PC。他们俩对电脑都不是很了解。

### 问题的由来

有一天，她需要在 MacBook 上的 Parallels Desktop 里运行的 Ubuntu 20 虚拟机中使用代理。目的是把虚拟机里的流量路由到 macOS 宿主机上运行的代理客户端（FlClash）。她完全不会，就向我哥哥求助。当然，他也不懂，于是这个任务就落到了我头上。

经过一番查询和尝试，我发现，在不开启虚拟网卡、只使用系统代理模式的情况下，需要对多个程序分别设置代理——终端、浏览器、apt、snap、git……每个都有不同的配置方式。

最麻烦的是，每次切换网络或重启虚拟机，都要重新配置一遍——一个一个来。

### 从文档到脚本到 GUI

我的第一反应是写一份详细的命令说明文档发给她。但看着那一屏幕的终端命令，我觉得对一个几乎不用命令行的人来说，这太复杂了。

于是我做了一个 shell 脚本。好一些，但还是不够方便——她得打开终端，找到脚本，运行它，还得记住选什么参数。

后来我想：不如一步到位？做一个图形界面，带简单的开关。点一下开启，点一下关闭。不用终端，不用命令，不用纠结。

### GTK4 的意外

我是一个喜欢尝试新东西的人，所以 GUI 用了最新的 GTK4 来做。看起来很现代，用起来很流畅，我很满意。

然后我发现她的 Ubuntu 虚拟机是 20.04 版本，不支持 GTK4。

唉……

所以我把 UI 层换成了 GTK3 重做了一遍，同时保留了 GTK4 版本。现在有两个版本——一个为了兼容，一个为了未来。

### 为什么选择 Rust？

选 Rust 是因为它的安全性和高性能。这个工具需要修改配置文件、调用系统命令，我不希望程序崩溃或者把用户的配置搞坏。加上它出色的性能，应用启动瞬间完成，操作响应也非常流畅。

### 为什么要开源？

说实话，我差点没发布这个项目。它感觉太简单了——不过是一些 shell 命令和 gsettings 调用的包装。

但后来我想，也许还有人跟我一样，也在帮朋友解决同样的问题。也许有个学生，或者某个帮室友的人，也在一个个地配置代理，每次重启都要重来一遍。要是他能找到这个项目，能省点事就好了。

所以最后还是决定开源出来。

### 后续

我希望哥哥能如愿以偿。也希望这个小程序能帮上忙——不只是代理设置，而是能增进他们之间的感情。也许有一天她会在 GitHub 上看到这个项目，然后微微一笑，想起这一切的开始。

有时候做一个东西最好的动力，就是单纯地想帮一个人。

我跟我哥嘛，就这样。

---

**Stud-MuYi**（木易同学）
