pub mod variants;

use serde::{Deserialize, Serialize};
use std::cmp::PartialEq;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(feature = "gui")]
use crate::scene::SceneEdit;
#[cfg(feature = "gui")]
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TnkiConfigId(usize);

/// A trait that can be implemented to provide a unique id to Configuration structures.
/// This can also be used for enums that only contain Configurable(s)
/// Note that all structures generated through the generation macros automatically implement this trait
pub trait Configurable {
    fn id(&self) -> TnkiConfigId;
}

/// A trait that can be implemented to provide a configurable user interface when a gui is used
#[cfg(feature = "gui")]
pub trait ConfigurableUi {
    /// Updates the ui and the passed scene file if the configuration changed.
    /// If the return value is true the caller needs to update the scene because of the change
    /// This is helpfull when the caller has control over the underlying data, e.g. a BsdfPlugin
    fn configurable_ui(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::CtxRef,
        scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
    ) -> bool;
}

impl TnkiConfigId {
    pub fn gen() -> TnkiConfigId {
        static ID_COUNTER: AtomicUsize = AtomicUsize::new(0);
        let mut id = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        if id == usize::MAX {
            warn!("Exceeded maximum number of config ids : wrapping arround");
            id = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        }
        TnkiConfigId(id)
    }

    /// Returns an invalid config id
    pub fn invalid() -> TnkiConfigId {
        TnkiConfigId(usize::MAX)
    }
}

impl Default for TnkiConfigId {
    fn default() -> Self {
        TnkiConfigId::gen()
    }
}

/// Generates a configuration structure for anonymous struct. This variant can't produce automatic TnkiConfigIds
#[macro_export]
macro_rules! gen_anonymous_struct_config {
    ( $configstructname:ident for $structname:ident,  { $(#[$serdemetas:meta])* $typename:ty = $defaultvalue:expr }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname(pub $(#[$serdemetas])* $typename);

        impl $configstructname {
            pub fn new() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(config)
            }
        }
    };
}

/// TODO: nicer explanation, examples
///
/// Create a configuration structure for a given struct.
/// The given struct must have a new constructor taking as a single argument the configuration structure.
/// This also creates an id on the configuration structure that can be used if needed (e.g. to give unique handles while editting the scene)
#[macro_export]
macro_rules! gen_struct_config {
    // Struct without any member (except the automatically generated id)
    ( $configstructname:ident for $structname:ident) => {

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname{
            #[serde(skip)]
            id : crate::base::configparsing::TnkiConfigId
        }

        impl $configstructname {
            pub fn new() -> $configstructname {
                $configstructname { id : crate::base::configparsing::TnkiConfigId::gen() }
            }
        }

        impl Default for $configstructname {
            fn default() -> $configstructname {
                $configstructname { id : crate::base::configparsing::TnkiConfigId::gen() }
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(config)
            }
        }

        impl crate::base::configparsing::Configurable for $configstructname{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                self.id
            }
        }

    };
    // General case
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta])* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

        $(
            paste!{
            pub fn [<default_ $param>]() -> $typename{
                $defaultvalue
            }
            }
        )*

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            #[serde(default = $paramliteral ) ]
            pub $param: $typename ,
            )*
            #[serde(skip)]
            id : crate::base::configparsing::TnkiConfigId
        }

        impl $configstructname {
            pub fn new( $( $param : $typename ),* ) -> Self {
                $configstructname {
                    $($param),*,
                    id : crate::base::configparsing::TnkiConfigId::gen(),
                }
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*
                    id : crate::base::configparsing::TnkiConfigId::gen(),
                }
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(config)
            }
        }

        impl crate::base::configparsing::Configurable for $configstructname{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                self.id
            }
        }
    };
    // General case with custom output for constructor
    ( $configstructname:ident for $structname:ident -> $outputtype:ty,  { $( $(#[$serdemetas:meta])* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

        $(
            paste!{
            pub fn [<default_ $param>]() -> $typename{
                $defaultvalue
            }
            }
        )*

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            #[serde(default = $paramliteral ) ]
            pub $param: $typename ,
            )*
            #[serde(skip)]
            id : crate::base::configparsing::TnkiConfigId
        }

        impl $configstructname {
            pub fn new( $( $param : $typename ),* ) -> Self {
                $configstructname {
                    $($param),*,
                    id : crate::base::configparsing::TnkiConfigId::gen(),
                }
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*,
                    id : crate::base::configparsing::TnkiConfigId::gen(),
                }
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(config)
            }
        }

        impl From<$configstructname> for $outputtype {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $outputtype {
                $structname::new(config)
            }
        }

        impl crate::base::configparsing::Configurable for $configstructname{
            pub fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                self.id
            }
        }
    };
    // Variants without any associated struct
    // General case without associated struct
    ( $configstructname:ident,  { $( $(#[$serdemetas:meta])* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

        $(
            paste!{
                pub fn [<default_ $param>]() -> $typename{
                    $defaultvalue
                }
            }
        )*

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            #[serde(default = $paramliteral ) ]
            pub $param: $typename ,
            )*
            #[serde(skip)]
            id : crate::base::configparsing::TnkiConfigId
        }

        impl $configstructname {
            #[allow(dead_code)] // Not all config struct necesarly need this
            pub fn new( $( $param : $typename ),* ) -> Self {
                $configstructname {
                    $($param),*,
                    id : crate::base::configparsing::TnkiConfigId::gen()
                }
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*
                    id : crate::base::configparsing::TnkiConfigId::gen()
                }
            }
        }

        impl crate::base::configparsing::Configurable for $configstructname{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                self.id
            }
        }
    };
}

/// Create a configuration structure for a given struct.
/// The given struct must have all the corresponding fields (either as configs or identical) in the `new` constructor.
/// Conversion from configuration structures are automatically performed when needed (e.g TextureConfig -> Texture)
/// Note that this cannot be used for container types (e.g. Option<>, Arc<>, etc..), `gen_struct_config` should be used in place.
#[macro_export]
macro_rules! gen_struct_config_with_attributes {
    // Anonymous struct
    ( $configstructname:ident for $structname:ident,  { $(#[$serdemetas:meta])* $typename:ty = $defaultvalue:expr } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname($(#[$serdemetas])* $typename);

        impl $configstructname {
            pub fn new() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname(config.0.into())
            }
        }

    };
    // General case
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta])* $param:ident : $typename:ty = $defaultvalue:expr ),* $(,)? }  ) => {

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            pub $param: $typename ,
            )*
        }

        impl $configstructname {
            pub fn new($($param: $typename ),*) -> Self {
                $configstructname {
                    $($param),*
                }
             }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*
                }
             }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(
                    $( From::<$typename>::from(config.$param) ),*
                )
            }
        }
    };
}

/// TODO: nice explanation, examples
#[macro_export]
macro_rules! gen_enum_config {
    // For enumarated enums (not holding any inner type)
    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta])* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute,
            )*
        }

        impl From<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            fn from(config: $enumnameconfig) -> $enumname {
                match config{
                    $($enumnameconfig::$enumattribute => $enumname::$enumattribute ,)*
                }
            }
        }
    };

    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta])* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute($configtypename),
            )*
        }

        $(
            impl From<$configtypename> for $enumnameconfig {
                /// Create a new enum from a given configuration
                fn from(config: $configtypename) -> $enumnameconfig {
                    $enumnameconfig::$enumattribute(config)
                }
            }
        )*

        impl From<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            fn from(config: $enumnameconfig) -> $enumname {
                match config{
                    $($enumnameconfig::$enumattribute(enum_config) => $enumname::$enumattribute(<$configtypename>::from(enum_config).into()) ,)*
                }
            }
        }
    };
    // Variants without an associated enum
    // For enumarated enums (not holding any inner type) without an associated enum
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta])* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute,
            )*
        }
    };
    // without an associated enum
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta])* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute($configtypename),
            )*
        }

        $(
            impl From<$configtypename> for $enumnameconfig {
                /// Create a new enum from a given configuration
                fn from(config: $configtypename) -> $enumnameconfig {
                    $enumnameconfig::$enumattribute(config)
                }
            }
        )*
    };
}
