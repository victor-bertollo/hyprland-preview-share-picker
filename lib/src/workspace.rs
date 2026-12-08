#[derive(Clone, Debug)]
pub struct Workspace {
    // id of wayland workspace
    pub id: u64,
    // workspace name
    pub name: String,
    // outputs conencted with workspace
    pub outputs: Vec<String>,
}

impl Workspace {
    // Parse a workspace sharing list string as provided by the `XDPH_WORKSPACE_SHARING_LIST_V3` env
    // which is set by the hyprland desktop portal
    //
    // see: https://github.com/hyprwm/xdg-desktop-portal-hyprland/blob/4a29b0e06e7700e61c9c30edbc7e5b143b7b7900/src/shared/ScreencopyShared.cpp#L93
    pub fn parse_list(workspace_list: &str) -> Vec<Workspace> {
        let mut workspaces = Vec::new();
        let mut str = workspace_list;

        'outer: while !str.is_empty() {
            let Some(id_sep_pos) = str.find("[HN>]") else {
                log::warn!("found no workspace id separator");
                break;
            };
            let Ok(id) = str[0..id_sep_pos].parse::<u64>() else {
                log::warn!("workspace id cannot be parsed to unsigned integer");
                break;
            };

            str = &str[id_sep_pos + 5..];
            let Some(name_sep_pos) = str.find(":") else {
                log::warn!("found no workspace name separator");
                break;
            };
            let Ok(name_len) = str[0..name_sep_pos].parse::<usize>() else {
                log::warn!("workspace name length cannot be parsed to unsigned integer");
                break;
            };

            str = &str[name_sep_pos + 1..];
            let name = str[0..name_len].to_string();
            let Some(outputs_num_sep_pos) = str.find("[HM>]") else {
                log::warn!("found no number of workspace outputs separator");
                break;
            };

            str = &str[outputs_num_sep_pos + 5..];
            let Some(outputs_sep_pos) = str.find(":") else {
                log::warn!("found no workspace outputs separator");
                break;
            };
            let Ok(outputs_num) = str[0..outputs_sep_pos].parse::<usize>() else {
                log::warn!("number of workspace outputs cannot be parsed to unsigned integer");
                break;
            };

            str = &str[outputs_sep_pos + 1..];
            let mut outputs = Vec::with_capacity(outputs_num);

            for i in 0..outputs_num {
                let Some(output_name_sep_pos) = str.find(":") else {
                    log::warn!("found no output name separator for output {i}");
                    break 'outer;
                };
                let Ok(output_name_len) = str[0..output_name_sep_pos].parse::<usize>() else {
                    log::warn!("output name length cannot be parsed to unsigned integer");
                    break 'outer;
                };

                str = &str[output_name_sep_pos + 1..];
                let output_name = &str[0..output_name_len];
                str = &str[output_name_len..];
                outputs.push(output_name.to_string());
            }

            let Some(rest) = str.strip_prefix("[HE>]") else {
                log::warn!("found no workspace end separator");
                break;
            };

            str = rest;
            workspaces.push(Workspace { id, name, outputs });
        }

        return workspaces;
    }
}
