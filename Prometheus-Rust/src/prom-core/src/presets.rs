// built in presets, mirroring src/presets.lua

use crate::lex::LuaVersion;
use crate::names::GenKind;
use crate::pipeline::{ConfVal, Config, StepSpec};

fn sp(name: &str) -> StepSpec {
    StepSpec {
        name: name.to_string(),
        settings: Vec::new(),
    }
}

fn with(mut s: StepSpec, k: &str, v: ConfVal) -> StepSpec {
    s.settings.push((k.to_string(), v));
    s
}

fn base(steps: Vec<StepSpec>) -> Config {
    Config {
        lua_version: LuaVersion::Lua51,
        pretty: false,
        semicolons: true,
        literal_parens: 0.2,
        source_map: false,
        source_map_include_sources: true,
        seed: 0,
        var_name_prefix: String::new(),
        name_generator: GenKind::Letters,
        steps,
        allow_classes: false,
        allow_declarations: false,
    }
}

pub fn names() -> Vec<&'static str> {
    vec!["Cff", "Medium", "MediumLite", "Minify", "Packed", "Strong", "Vmify", "Weak"]
}

pub fn get(name: &str) -> Option<Config> {
    let cfg = match name {
        "Minify" => base(vec![]),
        "Weak" => base(vec![
            sp("Cff"),
            with(
                with(sp("ConstantArray"), "Threshold", ConfVal::Num(1.0)),
                "StringsOnly",
                ConfVal::Bool(true),
            ),
            sp("WrapInFunction"),
        ]),
        "Cff" => base(vec![sp("Cff")]),
        "Vmify" => base(vec![sp("Vmify")]),
        "Medium" => base(vec![
            sp("Vmify"),
            with(sp("EncryptStrings"), "HoistVmStrings", ConfVal::Bool(true)),
            with(sp("AntiTamper"), "UseDebug", ConfVal::Bool(false)),
            with(
                with(
                    with(
                        with(
                            with(sp("ConstantArray"), "Threshold", ConfVal::Num(1.0)),
                            "StringsOnly",
                            ConfVal::Bool(true),
                        ),
                        "Shuffle",
                        ConfVal::Bool(true),
                    ),
                    "Rotate",
                    ConfVal::Bool(true),
                ),
                "LocalWrapperThreshold",
                ConfVal::Num(0.0),
            ),
            with(sp("Cff"), "ExcludeVm", ConfVal::Bool(true)),
            sp("NumbersToExpressions"),
            // the wrapper is the outermost layer, like the reference presets
            sp("WrapInFunction"),
        ]),
        "MediumLite" => base(vec![
            sp("Vmify"),
            with(sp("AntiTamper"), "UseDebug", ConfVal::Bool(false)),
            with(
                with(
                    with(
                        with(
                            with(sp("ConstantArray"), "Threshold", ConfVal::Num(1.0)),
                            "StringsOnly",
                            ConfVal::Bool(true),
                        ),
                        "Shuffle",
                        ConfVal::Bool(true),
                    ),
                    "Rotate",
                    ConfVal::Bool(true),
                ),
                "LocalWrapperThreshold",
                ConfVal::Num(0.0),
            ),
            with(sp("Cff"), "ExcludeVm", ConfVal::Bool(true)),
            sp("WrapInFunction"),
        ]),
        "Packed" => base(vec![
            sp("Vmify"),
            with(sp("EncryptStrings"), "HoistVmStrings", ConfVal::Bool(true)),
            with(sp("AntiTamper"), "UseDebug", ConfVal::Bool(false)),
            with(
                with(
                    with(
                        with(
                            with(sp("ConstantArray"), "Threshold", ConfVal::Num(1.0)),
                            "StringsOnly",
                            ConfVal::Bool(true),
                        ),
                        "Shuffle",
                        ConfVal::Bool(true),
                    ),
                    "Rotate",
                    ConfVal::Bool(true),
                ),
                "LocalWrapperThreshold",
                ConfVal::Num(0.0),
            ),
            with(sp("Cff"), "ExcludeVm", ConfVal::Bool(true)),
            sp("NumbersToExpressions"),
            sp("WrapInFunction"),
            // terminal stage: compress everything above into one loader
            sp("Pack"),
        ]),
        "Strong" => base(vec![
            sp("Vmify"),
            with(sp("EncryptStrings"), "HoistVmStrings", ConfVal::Bool(true)),
            with(sp("AntiTamper"), "UseDebug", ConfVal::Bool(false)),
            sp("Cff"),
            with(
                with(
                    with(
                        with(
                            with(sp("ConstantArray"), "Threshold", ConfVal::Num(1.0)),
                            "StringsOnly",
                            ConfVal::Bool(true),
                        ),
                        "Shuffle",
                        ConfVal::Bool(true),
                    ),
                    "Rotate",
                    ConfVal::Bool(true),
                ),
                "LocalWrapperThreshold",
                ConfVal::Num(0.0),
            ),
            with(
                sp("NumbersToExpressions"),
                "NumberRepresentationMutation",
                ConfVal::Bool(true),
            ),
            sp("WrapInFunction"),
        ]),
        _ => return None,
    };
    Some(cfg)
}
