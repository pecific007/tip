# Tip:
![License](https://img.shields.io/badge/license-BSD_2_Clause-blue.svg) \
TIP: TODOs-Issues-Progress \
It is a todo/issue tracker inspired by [tatr](https://github.com/tsoding/tatr). \
It is primarily made for and tested on Linux ([Arch](https://archlinux.org/) btw). It passes the tests on macOS (in CI) and Windows \
(I have tested it on Windows and it works, but PowerShell is annoying with the `@` signs, so you have to quote them like `PS C:\> tip project show '@all'`).

### Usage:

```console
$ tip
Error parsing arguments: Not enough arguments provided

Usage: tip <project> [command] (function)
    -- project:
          <project>        The name of the project
    -- commands:
           create          to create project|tip
           update          to update project|tip
           delete          to delete project|tip
           show            to search project|tip
    -- functions:
           @project        create new project
           @tip            create new tip
           @where          specify a condition
Not implemented: use `help command|function <name>` to learn more about them.
```
```console
$ tip imgv create @project
Created new project

$ tip imgv create @tip 4 Add file explorer
Created new tip

$ tip imgv show @all
Results:
@id:001 | @title:Add file explorer | @critical:4 | @done:false

$ tip imgv show @where done is true
No data found.

$ tip imgv show @where title is 'Add file explorer' and id is 1
Results:
@id:001 | @title:Add file explorer | @critical:4 | @done:false

$ tip imgv update @set done:true @where id is 1
Updated tip file(s)

$ tip imgv update @set critical:8 @where title is 'Add file explorer'
Updated tip file(s)

$ tip imgv show @where title is 'Add file explorer' and id is 1
Results:
@id: 001 | @title: Add file explorer | @critical: 8 | @done: true
```

### Examples:
1) This will create a new project called imgv
    ```console
    $ tip imgv create @project
    ```

2) This will create a new tip with title = 'fix bug in main.c at line 30' and critical = 10
    ```console
    $ tip imgv create @tip 10 'fix bug in main.c at line 30'
    ```

3) This will show all the tips within `$HOME/.tip/imgv/` directory where `@done:false`
    ```console
    $ tip imgv show @all
    ```

4) This will show all the tips where the condition is true
    ```console
    $ tip imgv show @where title is 'Hello world' and critical lt 4
    ```

4) This will update one value for the tips where the condition is true
    ```console
    $ tip imgv update @set critical:3 @where id is 1
    ```

This will create a directory `$HOME/.tip/` (`tip_dir`) where `$HOME` is an environment variable (in UNIX /home/&lt;username&gt;). \
Creating a new project it will create a new directory as the same name as the project in the `tip_dir` so for this example it will create a directory `tip_dir/imgv`. And it will also create a `000.tip` file that will contain the meta-data about the project like the location of the project etc.

- The `000.tip` file will have this data:
  ```tip
  @project:imgv
  @path:/home/pecific007/Projects/imgv/
  @count:2
  ```
Adding a new `tip` will create a file in the project file (`tip_dir/imgv`) with it's name being the `id` like `001.tip`.

- The `001.tip` file will have this data:
  ```tip
  @title:Add file explorer
  @critical:4
  @done:false
  ```
  will be adding more data like date-time, etc.

## TODOs:
- [ ] implement commands
  - [x] create
  - [ ] delete
  - [x] update
  - [x] show
- [ ] implement functions
  - [x] all
  - [x] project
  - [x] tip
  - [x] where
  - [x] set
- [x] separate into crates and modules
- [x] decide on a good structure for providing command lines arguments

## Installation:

These are the steps to install this project on your machine.
Make sure you have already installed:
- [Git](https://git-scm.com)
- [Rust programming language](https://rust-lang.org)
- Cargo - Rust package manager

### Steps:
1. Clone the [repository](https://github.com/pecific007/tip.git) and cd into the repo (`cd ./tip`)
2. Build the project and make sure it works as expected using cargo:
    ```bash
    ~/tip/$ cargo build
    ~/tip/$ cargo test
    ~/tip/$ cargo run
    ```
3. After that, run the following command to install:
    ```bash
    ~/tip/$ cargo install --path .
    ```
4. Once it installs, make sure your `$PATH` has `$HOME/.cargo/bin`. If not, add this to your `.bashrc` or `.zshrc`:
    ```bash
    export PATH="$HOME/.cargo/bin:$PATH"
    ```
    On Windows you have to go to 'Edit Environment Variables' and add the path (`%USERPROFILE%/.cargo/bin`).
