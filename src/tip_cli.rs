use std::{env, fs, io::prelude::*, path::Path};

#[allow(unused_imports)]
use crate::{
    Command, CommandTypes, Condition, Cursor, FunctionTypes, ParseFile, TipColTypes, TipFile,
};

#[derive(Debug, Clone, PartialEq)]
pub struct TipCli {
    pub tip_dir: String,
    pub project_name: String,
    pub command: Command,
}

impl TipCli {
    pub fn init(cmd_args: &[String]) -> Result<Self, String> {
        let home_dir = match env::home_dir() {
            Some(path) => format!("{}", path.display()),
            None => return Err("Error: could not find the home directory".to_string()),
        };
        let tip_dir = format!("{home_dir}/.tip");
        if !Path::new(tip_dir.as_str()).is_dir() {
            fs::create_dir(&tip_dir).map_err(|_| "Error: tip dir couldn't be created")?;
        }
        let project_name = cmd_args[1].clone();
        // if !Path::new(format!("{tip_dir}/{project_name}").as_str()).is_dir() {
        //     return Err("Error: project not found.".to_string());
        // }
        let command = Command::new(
            cmd_args[2].to_lowercase().as_str(),
            cmd_args[3].to_lowercase().as_str(),
            cmd_args[4..].to_vec(),
        )?;
        Ok(Self {
            tip_dir,
            project_name,
            command,
        })
    }

    pub fn perform(&self) -> Cursor {
        match self.command.ctype {
            CommandTypes::Create => match self.command.func.ftype {
                FunctionTypes::Project => Cursor {
                    list: None,
                    ok: self.create_new_project(),
                },
                FunctionTypes::Tip => Cursor {
                    list: None,
                    ok: self.create_new_tip(),
                },
                other => Cursor {
                    list: None,
                    ok: Err(format!(
                        "Error: invalid function for this command: {}",
                        other.to_str()
                    )),
                },
            },
            CommandTypes::Show => match self.command.func.ftype {
                FunctionTypes::All => match self.show_all_tips() {
                    Ok(r) => Cursor {
                        list: Some(r),
                        ok: Ok(()),
                    },
                    Err(e) => Cursor {
                        list: None,
                        ok: Err(format!("Couldn't show tips: {e}")),
                    },
                },
                // TODO: ADD BETTER ERROR HANDLING!!
                FunctionTypes::Where => match self.show_tips_where() {
                    Ok(r) => Cursor {
                        list: Some(r),
                        ok: Ok(()),
                    },
                    Err(e) => Cursor {
                        list: None,
                        ok: Err(format!("Couldn't show tips: {e}")),
                    },
                },
                _ => Cursor {
                    list: None,
                    ok: Err(String::from("Not implimented")),
                },
            },
            CommandTypes::Update => match self.command.func.ftype {
                FunctionTypes::Set => Cursor {
                    list: None,
                    ok: self.update_tips_where(),
                },
                _ => Cursor {
                    list: None,
                    ok: Err(String::from("Not implimented")),
                },
            },

            _ => Cursor {
                list: None,
                ok: Err(String::from("Not implemented")),
            },
        }
    }

    pub fn get_full_path(&self) -> String {
        format!("{}/{}", self.tip_dir, self.project_name)
    }

    fn create_new_project(&self) -> Result<(), String> {
        let new_project_dir_name = self.get_full_path();
        _ = fs::create_dir(&new_project_dir_name);
        let currdir = env::current_dir()
            .map_err(|e| format!("Error: couldn't get the current directory: {e}"))?;
        let meta_data = format!(
            "@project:{}\n@path:{}\n@count:1\n",
            self.project_name,
            currdir.display()
        );
        let mut meta_file = fs::File::create(format!("{}/000.tip", new_project_dir_name))
            .map_err(|e| format!("Error: couldn't create metadata file: {e}"))?;
        meta_file
            .write_all(meta_data.clone().as_bytes())
            .map_err(|e| format!("Error: couldn't write to metadata file: {e}"))?;
        Ok(())
    }

    fn create_new_tip(&self) -> Result<(), String> {
        let meta_file = fs::read_to_string(format!("{}/000.tip", self.get_full_path()))
            .map_err(|e| format!("Error opening metadaa file: {e}"))?;
        let mut meta_parsed = ParseFile::parse_meta_file(&meta_file)?;
        let new_tip_file_path = format!("{}/{:03}.tip", self.get_full_path(), meta_parsed.count);
        let func_args = self.command.func.args.clone();
        let critical: u8 = func_args[0].trim().parse().map_err(|_| {
            "Wrong datatype: critical(first argument) must be an unsigned integer".to_string()
        })?;
        // if !Path::new(meta_parsed.path.trim()).is_dir() {
        //     return Err(String::from("Error: Project doesn't exists on the path."));
        // }
        let mut title = String::new();
        // This means we don't have to pass the title as one argument
        func_args[1..].iter().for_each(|line| {
            for ch in line.chars() {
                title.push(ch);
            }
            title.push(' ');
        });
        meta_parsed.update_meta_for_new_tip(self)?;
        let mut new_tip_file =
            fs::File::create(new_tip_file_path).map_err(|_| "Error: couldn't create tip file")?;
        let new_file_content = format!(
            "@title:{}\n@critical:{}\n@done:{}\n",
            title.trim(),
            critical,
            false
        );
        new_tip_file
            .write_all(new_file_content.as_bytes())
            .map_err(|e| format!("Couldn't write to new tip file: {e}"))?;
        Ok(())
    }

    fn show_all_tips(&self) -> Result<Vec<TipFile>, String> {
        // For now it will show all tips that have `@done:false`
        let mut res: Vec<TipFile> = vec![];
        let meta_file = fs::read_to_string(format!("{}/000.tip", self.get_full_path()))
            .map_err(|e| format!("Error opening metadata file: {e}"))?;
        let meta_parsed = ParseFile::parse_meta_file(&meta_file)?;
        for i in 1..meta_parsed.count {
            let file_content = fs::read_to_string(format!("{}/{:03}.tip", self.get_full_path(), i))
                .map_err(|e| format!("Error opening tip file: {e}"))?;
            let file_parsed = ParseFile::parse_tip_file(file_content.as_str(), i)?;
            if file_parsed.done == TipColTypes::Done(false) {
                res.push(file_parsed);
            }
        }
        Ok(res)
    }

    fn show_tips_where(&self) -> Result<Vec<TipFile>, String> {
        let mut res: Vec<TipFile> = vec![];
        let expr = Condition::parse_expression(self.command.func.args.clone());
        let meta_file = fs::read_to_string(format!("{}/000.tip", self.get_full_path()))
            .map_err(|e| format!("Error opening metadata file: {e}"))?;
        let meta_parsed = ParseFile::parse_meta_file(&meta_file)?;
        for i in 1..meta_parsed.count {
            let file_content = fs::read_to_string(format!("{}/{:03}.tip", self.get_full_path(), i))
                .map_err(|e| format!("Error opening tip file: {e}"))?;
            let file_parsed = ParseFile::parse_tip_file(file_content.as_str(), i)?;
            if expr.operator == Condition::AND {
                let lt_con =
                    Condition::compare(*expr.rhs.get_val_condition()?, file_parsed.clone())?;
                let rt_con = Condition::compare(
                    *expr.rhs.get_val_condition()?.clone(),
                    file_parsed.clone(),
                )?;
                if lt_con && rt_con {
                    res.push(file_parsed);
                }
            } else if expr.operator == Condition::OR {
                let lt_con =
                    Condition::compare(*expr.lhs.get_val_condition()?, file_parsed.clone())?;
                let rt_con = Condition::compare(
                    *expr.rhs.get_val_condition()?.clone(),
                    file_parsed.clone(),
                )?;
                if lt_con || rt_con {
                    res.push(file_parsed);
                }
            } else {
                let res_expression = Condition::compare(expr.clone(), file_parsed.clone())?;
                if res_expression {
                    res.push(file_parsed);
                }
            }
        }
        Ok(res)
    }

    fn update_tips_where(&self) -> Result<(), String> {
        // $ tip imgv update @set done:true @where id is 1
        // In future might also support @all
        // Multiple values cannot be updated in a single file. But one value can be updated in multiple files.

        let new_kv: Vec<String> = self.command.func.args[0]
            .split(':')
            .map(|v| v.to_string())
            .collect();

        // What the fuck is this 😭
        let mut where_args = vec![
            "project".to_string(),
            self.project_name.clone(),
            "show".to_string(),
        ];
        where_args.extend_from_slice(&self.command.func.args[1..]);
        let where_setup = TipCli::init(&where_args)?;
        let where_cursor = where_setup.perform();

        where_cursor.ok?;

        if let Some(list) = where_cursor.list {
            for item in list {
                let new_content = match new_kv[0].as_str() {
                    // ID is immutable
                    "title" => TipFile {
                        id: item.id.clone(),
                        title: TipColTypes::Title(new_kv[1].clone()),
                        critical: item.critical,
                        done: item.done,
                    },
                    "critical" => {
                        let new_val = new_kv[1]
                            .parse::<u8>()
                            .map_err(|_| format!("Update: Wrong datatype for {}", new_kv[0]))?;
                        TipFile {
                            id: item.id.clone(),
                            title: item.title,
                            critical: TipColTypes::Critical(new_val),
                            done: item.done,
                        }
                    }
                    "done" => {
                        let new_val = new_kv[1]
                            .parse::<bool>()
                            .map_err(|_| format!("Update: Wrong datatype for {}", new_kv[0]))?;
                        TipFile {
                            id: item.id.clone(),
                            title: item.title,
                            critical: item.critical,
                            done: TipColTypes::Done(new_val),
                        }
                    }
                    _ => return Err(format!("Update: Invalid column name: {}", new_kv[0])),
                };
                let og_tip_file_path = format!("{}/{:03}.tip", self.get_full_path(), item.id);
                let new_tip_file_path = format!("{og_tip_file_path}.tmp");
                let mut new_tip_file = fs::File::create(&new_tip_file_path)
                    .map_err(|_| "Update: couldn't create tip file")?;
                new_tip_file
                    .write_all(format!("{}", new_content).as_bytes())
                    .map_err(|e| format!("Update: Couldn't write to new tip file: {e}"))?;
                fs::rename(&new_tip_file_path, &og_tip_file_path)
                    .map_err(|e| format!("Update: couldn't rename temp tip file: {e}"))?;
            }
        }

        Ok(())
    }
}

// This stuff is more like integration testing, I should do that at some piont
#[cfg(test)]
mod test {
    use crate::Function;

    use super::*;

    #[test]
    fn tip_init_works() {
        let args = vec![
            String::from("current_project"),
            String::from("tip"),
            String::from("create"),
            String::from("@project"),
        ];
        let tip_cli = TipCli::init(&args).expect("init failed");
        let command = Command::new("create", "@project", vec![]).expect("command new failed");
        let home_dir = env::var("HOME").expect("Error: could not find the home directory");
        let tip_dir = format!("{home_dir}/.tip");
        let project_name = args[1].clone();
        let tip_want = TipCli {
            tip_dir,
            project_name,
            command,
        };
        assert_eq!(tip_cli, tip_want);
    }
    #[test]
    fn perform_function_create_works() {
        let args = vec![
            String::from("current_project"),
            String::from("tip"),
            String::from("create"),
            String::from("@project"),
        ];
        // Assuming these will not error out.
        fs::create_dir("temp").expect("temp dir not created");
        let mut tip_cli = TipCli::init(&args).expect("init failed");
        tip_cli.tip_dir = "./temp".to_string();
        let cursor_want = Cursor {
            list: None,
            ok: Ok(()),
        };
        let cursor_got = tip_cli.perform();
        assert_eq!(cursor_got, cursor_want);
        fs::remove_dir_all(tip_cli.tip_dir)
            .map_err(|e| format!("couldn't remove directory: {e}"))
            .unwrap();
    }
    fn setup_for_new_tip(dir_name: &str, project_name: &str) {
        match fs::create_dir(dir_name) {
            Ok(res) => res,
            Err(error) => match error.kind() {
                std::io::ErrorKind::AlreadyExists => {}
                _ => {
                    panic!("Error: {error}")
                }
            },
        }
        let cmd_setup = Command::new("create", "@project", vec![]).expect("setup: failed cmd new");
        let tip_cli_setup = TipCli {
            tip_dir: dir_name.to_string(),
            project_name: project_name.to_string(),
            command: cmd_setup,
        };
        tip_cli_setup.perform();
    }
    #[test]
    fn perform_function_tip_works() {
        let setup_dir_name = "perform_func_tip_1";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        let cmd = Command::new(
            "create",
            "@tip",
            vec!["4".to_string(), "Add file explorer".to_string()],
        )
        .expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_want = Cursor {
            list: None,
            ok: Ok(()),
        };
        let cursor_got = tip_cli.perform();
        assert_eq!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    #[test]
    fn tip_create_validation_works() {
        let setup_dir_name = "tip_create_validation_1";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        let cmd = Command::new(
            "create",
            "@tip",
            vec!["5".to_string(), "Add file explorer".to_string()],
        )
        .expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_got = tip_cli.perform();
        let cursor_want = Cursor {
            list: None,
            ok: Ok(()),
        };
        assert_eq!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    #[test]
    fn tip_create_validation_works_with_1() {
        let setup_dir_name = "tip_create_validation_2";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        let cmd = Command::new(
            "create",
            "@tip",
            vec!["1".to_string(), "Add file explorer".to_string()],
        )
        .expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_got = tip_cli.perform();
        let cursor_want = Cursor {
            list: None,
            ok: Ok(()),
        };
        assert_eq!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    #[test]
    fn tip_create_validation_works_with_10() {
        let setup_dir_name = "tip_create_validation_3";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        let cmd = Command::new(
            "create",
            "@tip",
            vec!["10".to_string(), "Add file explorer".to_string()],
        )
        .expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_got = tip_cli.perform();
        let cursor_want = Cursor {
            list: None,
            ok: Ok(()),
        };
        assert_eq!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    #[test]
    fn tip_create_validation_not_works() {
        let cmd_got = Command::new(
            "create",
            "@tip",
            vec!["100".to_string(), "Add file explorer".to_string()],
        );
        let function_want = Function {
            args: vec![],
            ftype: FunctionTypes::Tip,
        };
        let cmd_want = Command {
            ctype: CommandTypes::Create,
            func: function_want,
        };
        assert_ne!(cmd_got, Ok(cmd_want));
    }
    #[test]
    fn show_tips_works() {
        let setup_dir_name = "temp_show_tips_1";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        setup_create_new_tips(
            setup_dir_name,
            project_dir_name,
            "create",
            "@tip",
            vec!["10".to_string(), "Add file explorer".to_string()],
        )
        .expect("SETUP: CREATING TIP FAILED!");

        let cmd = Command::new("show", "@all", vec![]).expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_got = tip_cli.perform();
        let cursor_want = Cursor {
            list: Some(vec![TipFile {
                id: TipColTypes::Id(1),
                title: TipColTypes::Title(String::from("Add file explorer")),
                critical: TipColTypes::Critical(10),
                done: TipColTypes::Done(false),
            }]),
            ok: Ok(()),
        };
        assert_eq!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    #[test]
    fn show_tips_not_works() {
        let setup_dir_name = "temp_show_tips_2";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        setup_create_new_tips(
            setup_dir_name,
            project_dir_name,
            "create",
            "@tip",
            vec!["10".to_string(), "Add file explorer".to_string()],
        )
        .expect("SETUP: CREATING TIP FAILED!");

        let cmd = Command::new("show", "@all", vec![]).expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_got = tip_cli.perform();
        let cursor_want = Cursor {
            list: Some(vec![TipFile {
                id: TipColTypes::Id(1),
                title: TipColTypes::Title(String::from("Add file explorer")),
                critical: TipColTypes::Critical(10),
                done: TipColTypes::Done(true),
            }]),
            ok: Ok(()),
        };
        assert_ne!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    fn setup_create_new_tips(
        dir_set: &str,
        dir_prj: &str,
        cmd: &str,
        func: &str,
        args: Vec<String>,
    ) -> Result<(), String> {
        let cmd = Command::new(cmd, func, args).expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: dir_set.to_string(),
            project_name: dir_prj.to_string(),
            command: cmd,
        };
        let _cursor_setup = tip_cli.perform();
        match _cursor_setup.ok {
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        }
    }
    #[test]
    fn show_tips_where_works() {
        let setup_dir_name = "temp_show_tips_where_1";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        setup_create_new_tips(
            setup_dir_name,
            project_dir_name,
            "create",
            "@tip",
            vec!["10".to_string(), "Add file explorer".to_string()],
        )
        .expect("SETUP: CREATING TIP FAILED!");
        setup_create_new_tips(
            setup_dir_name,
            project_dir_name,
            "create",
            "@tip",
            vec!["4".to_string(), "improve API".to_string()],
        )
        .expect("SETUP: CREATING TIP FAILED!");

        let cmd = Command::new(
            "show",
            "@where",
            vec!["critical".to_string(), "is".to_string(), "4".to_string()],
        )
        .expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_got = tip_cli.perform();
        let cursor_want = Cursor {
            list: Some(vec![TipFile {
                id: TipColTypes::Id(2),
                title: TipColTypes::Title(String::from("improve API")),
                critical: TipColTypes::Critical(4),
                done: TipColTypes::Done(false),
            }]),
            ok: Ok(()),
        };
        assert_eq!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    #[test]
    fn show_tips_where_not_works() {
        let setup_dir_name = "temp_show_tips_where_2";
        let project_dir_name = "imgv";
        setup_for_new_tip(setup_dir_name, project_dir_name);
        setup_create_new_tips(
            setup_dir_name,
            project_dir_name,
            "create",
            "@tip",
            vec!["10".to_string(), "Add file explorer".to_string()],
        )
        .expect("SETUP: CREATING TIP FAILED!");
        setup_create_new_tips(
            setup_dir_name,
            project_dir_name,
            "create",
            "@tip",
            vec!["4".to_string(), "improve API".to_string()],
        )
        .expect("SETUP: CREATING TIP FAILED!");

        let cmd = Command::new(
            "show",
            "@where",
            vec!["critical".to_string(), "is".to_string(), "4".to_string()],
        )
        .expect("Error: creating new command");
        let tip_cli = TipCli {
            tip_dir: setup_dir_name.to_string(),
            project_name: project_dir_name.to_string(),
            command: cmd,
        };
        let cursor_got = tip_cli.perform();
        let cursor_want = Cursor {
            list: Some(vec![TipFile {
                id: TipColTypes::Id(1),
                title: TipColTypes::Title(String::from("Add file explorer")),
                critical: TipColTypes::Critical(10),
                done: TipColTypes::Done(true),
            }]),
            ok: Ok(()),
        };
        assert_ne!(cursor_got, cursor_want);
        fs::remove_dir_all(setup_dir_name).expect("couldn't remove directory");
    }
    // Will add test for update_tips_where
}
