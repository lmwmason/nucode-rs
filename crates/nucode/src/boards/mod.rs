//! Per-board definitions, generated from `nucode-boards` by `tools/gen_boards.py`.
//! Only the module for the selected board feature is compiled.

macro_rules! board {
    ($feature:literal, $module:ident) => {
        #[cfg(feature = $feature)]
        pub mod $module;
        #[cfg(feature = $feature)]
        pub(crate) use $module as selected;
    };
}

board!("nu32", nu32);
board!("nu40", nu40);
board!("nu40dk", nu40dk);
board!("nu53", nu53);
board!("nu54", nu54);
board!("nu54v", nu54v);
board!("nu54vdk", nu54vdk);
board!("nu54np", nu54np);
board!("nu80dk", nu80dk);
board!("nu95", nu95);
