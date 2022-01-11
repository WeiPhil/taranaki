#[cfg(feature = "gui")]
pub mod ui;
pub mod variants;

use serde::{Deserialize, Serialize};
use std::{
    cmp::PartialEq,
    sync::atomic::{AtomicUsize, Ordering},
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct TnkiConfigId(usize);

/// A trait that can be implemented to provide a unique id to Configuration structures.
/// This can also be used for enums that only contain Configurable(s)
/// Note that all structures generated through the generation macros automatically implement this trait
pub trait Configurable {
    fn id(&self) -> crate::base::configparsing::TnkiConfigId;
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

/// Generates a configuration structure for anonymous struct. This variant can't produce automatic crate::base::configparsing::TnkiConfigIds
#[macro_export]
macro_rules! gen_anonymous_struct_config {
    ( $configstructname:ident for $structname:ident,  { $(#[$serdemetas:meta])* $typename:ty = $defaultvalue:expr }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone, PartialEq)]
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

        impl crate::base::configparsing::Configurable for $configstructname{
            /// Anonymous structs always return an invalid config id
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                crate::base::configparsing::TnkiConfigId::invalid()
            }
        }

        paste!{
            /// Ensures the user implements both UpdateWith and From traits
            #[allow(dead_code)]
            fn [<$structname:snake _ is_from_configurable_and_update_with>](){
                fn is_from_configurable<T: From<$configstructname>>(){}
                is_from_configurable::<$structname>();
                #[cfg(feature = "gui")]{
                    fn is_update_with<T: From<$configstructname> + crate::base::configparsing::ui::UpdateWith<$configstructname>>(){}
                    is_update_with::<$structname>();
                }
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

        #[derive(serde::Deserialize, serde::Serialize, PartialEq, Debug, Clone)]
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

        impl crate::base::configparsing::Configurable for $configstructname{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                self.id
            }
        }

        paste!{
            /// Ensures the user implements both UpdateWith and From traits
            #[allow(dead_code)]
            fn [<$structname:snake _ is_from_configurable_and_update_with>](){
                fn is_from_configurable<T: From<$configstructname>>(){}
                is_from_configurable::<$structname>();
                #[cfg(feature = "gui")]{
                    fn is_update_with<T: From<$configstructname> + crate::base::configparsing::ui::UpdateWith<$configstructname>>(){}
                    is_update_with::<$structname>();
                }
            }
        }

    };
    // General case
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta])* $field:ident : $typename:ty = $defaultvalue:expr ),* $(,)? }  ) => {


        $(
            paste!{
                fn [<default_ $field>]() -> $typename{
                    $defaultvalue
                }
            }
        )*

        $(
            paste!{
                // Removes warning on fields that are skipped during serialization
                #[allow(dead_code)]
                fn [<skip_serialize_ $field>](value : &$typename) -> bool{
                    *value == $defaultvalue
                }
            }
        )*


        paste!{
            #[derive(serde::Deserialize, serde::Serialize, PartialEq, Debug, Clone)]
            pub struct $configstructname {
                $(
                $(#[$serdemetas])*
                #[serde(default = "default_" $field, skip_serializing_if = "skip_serialize_" $field) ]
                pub $field: $typename ,
                )*
                #[serde(skip)]
                id : crate::base::configparsing::TnkiConfigId
            }
        }

        impl $configstructname {
            pub fn new( $( $field : $typename ),* ) -> Self {
                $configstructname {
                    $($field),*,
                    id : crate::base::configparsing::TnkiConfigId::gen(),
                }
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($field: $defaultvalue,)*
                    id : crate::base::configparsing::TnkiConfigId::gen(),
                }
            }
        }

        impl crate::base::configparsing::Configurable for $configstructname{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                self.id
            }
        }

        paste!{
            /// Ensures the user implements both UpdateWith and From traits
            #[allow(dead_code)]
            fn [<$structname:snake _ is_from_configurable_and_update_with>](){
                fn is_from_configurable<T: From<$configstructname>>(){}
                is_from_configurable::<$structname>();
                #[cfg(feature = "gui")]{
                    fn is_update_with<T: From<$configstructname> + crate::base::configparsing::ui::UpdateWith<$configstructname>>(){}
                    is_update_with::<$structname>();
                }
            }
        }
    };
    // Variants without any associated struct
    // General case without associated struct
    ( $configstructname:ident,  { $( $(#[$serdemetas:meta])* $field:ident : $typename:ty = $defaultvalue:expr ),* $(,)? }  ) => {

        $(
            paste!{
                fn [<default_ $field>]() -> $typename{
                    $defaultvalue
                }
            }
        )*

        $(
            paste!{
                #[allow(dead_code)]
                fn [<skip_serialize_ $field>](value : &$typename) -> bool{
                    *value == $defaultvalue
                }
            }
        )*

        paste!{
            #[derive(serde::Deserialize, serde::Serialize, PartialEq, Debug, Clone)]
            pub struct $configstructname {
                $(
                $(#[$serdemetas])*
                #[serde(default = "default_" $field, skip_serializing_if = "skip_serialize_" $field) ]
                pub $field: $typename ,
                )*
                #[serde(skip)]
                id : crate::base::configparsing::TnkiConfigId
            }
        }

        impl $configstructname {
            #[allow(dead_code)] // Not all config struct necesarly need this
            pub fn new( $( $field : $typename ),* ) -> Self {
                $configstructname {
                    $($field),*,
                    id : crate::base::configparsing::TnkiConfigId::gen()
                }
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($field: $defaultvalue,)*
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
    // General case
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta])* $field:ident : $typename:ty = $defaultvalue:expr ),* $(,)? }  ) => {

        #[derive(serde::Deserialize, serde::Serialize, PartialEq, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            pub $field: $typename ,
            )*
        }

        impl $configstructname {
            pub fn new($($field: $typename ),*) -> Self {
                $configstructname {
                    $($field),*
                }
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($field: $defaultvalue,)*
                }
             }
        }

        impl crate::base::configparsing::Configurable for $configstructname{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                crate::base::configparsing::TnkiConfigId::invalid()
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(
                    $( From::<$typename>::from(config.$field) ),*
                )
            }
        }
    };
}

/// TODO: nice explanation, examples
#[macro_export]
macro_rules! gen_enum_config {
    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta])* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, PartialEq, Debug, Clone)]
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

        impl crate::base::configparsing::Configurable for $enumnameconfig{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                match &self {
                $(
                    $enumnameconfig::$enumattribute(config) => config.id(),
                )*
                }
            }
        }

        impl From<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            fn from(config: $enumnameconfig) -> $enumname {
                match config{
                    $($enumnameconfig::$enumattribute(enum_config) => $enumname::$enumattribute(<$configtypename>::from(enum_config).into()) ,)*
                }
            }
        }

        paste!{
            #[derive(PartialEq, Clone, Debug)]
            pub enum [<$enumname Type>]{
                $(
                $enumattribute,
                )*
            }

            impl std::fmt::Display for [<$enumname Type>] {
                fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            [<$enumname Type>]::$enumattribute => {
                                let string = stringify!([<$enumattribute:snake>]).split('_').map(|s|
                                    format!("{}{}",s.chars().nth(0).unwrap().to_uppercase(),&s[1..])
                                ).collect::<Vec<String>>();
                                write!(f, "{}", string.join(" "))
                            }
                        )*
                        _ => panic!("Enum config not defined for this enum variant!")
                    }
                }
            }

            impl [<$enumname Type>]{

                /// Returns the wrapped default config of the enum type
                pub fn into_default_config(self) -> $enumnameconfig {
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            [<$enumname Type>]::$enumattribute => $enumnameconfig::$enumattribute($configtypename::default()),
                        )*
                        _ => panic!("Enum config not defined for this enum variant!")
                    }
                }

            }
        }

        impl $enumnameconfig{

            paste!{

                /// Returns the type of the enum config
                pub fn enum_type(&self) -> [<$enumname Type>]{
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            $enumnameconfig::$enumattribute(_) => [<$enumname Type>]::$enumattribute,
                        )*
                        _ => panic!("Enum config not defined for this enum variant!")
                    }
                }
            }

            paste!{
                $(
                    pub fn [<into_ $enumattribute:snake>](self) -> Option<$configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _ref>](&self) -> Option<&$configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _mut>](&mut self) -> Option<&mut $configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }
                )*
            }
        }

        impl $enumname{
            paste!{
                /// Returns the type of the enum config
                pub fn enum_type(&self) -> [<$enumname Type>]{
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            $enumname::$enumattribute(_) => [<$enumname Type>]::$enumattribute,
                        )*
                        _ => panic!("Enum not defined for this enum variant!")
                    }
                }
            }

            paste!{
                $(
                    pub fn [<into_ $enumattribute:snake>](self) -> Option<$enumattribute>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumname::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _ref>](&self) -> Option<&$enumattribute>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumname::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _mut>](&mut self) -> Option<&mut $enumattribute>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumname::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }
                )*
            }
        }

        #[cfg(feature = "gui")]
        impl crate::base::configparsing::ui::UpdateWith<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            #[allow(unreachable_patterns)]
            fn update_with(&mut self, config: $enumnameconfig){
                match (self, config){
                    $(($enumname::$enumattribute(inner),$enumnameconfig::$enumattribute(enum_config)) => inner.update_with(enum_config) ,)*
                    (self_ref,config) => {
                        debug!("Replacing enum configuration variant");
                        *self_ref = config.into();
                    },
                }
            }
        }
    };
    // Variants without an associated enum
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta])* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, PartialEq, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute($configtypename),
            )*
        }

        impl crate::base::configparsing::Configurable for $enumnameconfig{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                match &self {
                $(
                    $enumnameconfig::$enumattribute(config) => config.id(),
                )*
                }
            }
        }

        $(
            impl From<$configtypename> for $enumnameconfig {
                /// Create a new enum from a given configuration
                fn from(config: $configtypename) -> $enumnameconfig {
                    $enumnameconfig::$enumattribute(config)
                }
            }
        )*

        impl $enumnameconfig{
            paste!{
                $(
                    pub fn [<into_ $enumattribute:snake>](self) -> Option<$configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _ref>](&self) -> Option<&$configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _mut>](&mut self) -> Option<&mut $configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }
                )*
            }
        }

    };
}

#[macro_export]
macro_rules! gen_nested_enum_config {

    ( $enumnameconfig:ident for $enumname:ident, { $( $enumattribute:ident : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(Debug, Clone, PartialEq)]
        #[derive(serde::Deserialize,serde::Serialize)]
        #[serde(untagged)]
        pub enum $enumnameconfig {
            $(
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

        impl crate::base::configparsing::Configurable for $enumnameconfig{
            fn id(&self) -> crate::base::configparsing::TnkiConfigId {
                match &self {
                $(
                    $enumnameconfig::$enumattribute(config) => config.id(),
                )*
                }
            }
        }

        impl From<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            fn from(config: $enumnameconfig) -> $enumname {
                match config{
                    $($enumnameconfig::$enumattribute(enum_config) => $enumname::$enumattribute(<$configtypename>::from(enum_config).into()) ,)*
                }
            }
        }

        paste!{
            #[derive(PartialEq, Clone, Debug)]
            pub enum [<$enumname Type>]{
                $(
                $enumattribute,
                )*
            }

            impl std::fmt::Display for [<$enumname Type>] {
                fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            [<$enumname Type>]::$enumattribute => {
                                let string = stringify!([<$enumattribute:snake>]).split('_').map(|s|
                                    format!("{}{}",s.chars().nth(0).unwrap().to_uppercase(),&s[1..])
                                ).collect::<Vec<String>>();
                                write!(f, "{}", string.join(" "))
                            }
                        )*
                        _ => panic!("Enum config not defined for this enum variant!")
                    }
                }
            }

            impl [<$enumname Type>]{

                /// Returns the wrapped default config of the enum type
                pub fn into_default_config(self) -> $enumnameconfig {
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            [<$enumname Type>]::$enumattribute => $enumnameconfig::$enumattribute($configtypename::default()),
                        )*
                        _ => panic!("Enum config not defined for this enum variant!")
                    }
                }

            }
        }

        impl $enumnameconfig{

            paste!{

                /// Returns the type of the enum config
                pub fn enum_type(&self) -> [<$enumname Type>]{
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            $enumnameconfig::$enumattribute(_) => [<$enumname Type>]::$enumattribute,
                        )*
                        _ => panic!("Enum config not defined for this enum variant!")
                    }
                }
            }

            paste!{
                $(
                    pub fn [<into_ $enumattribute:snake>](self) -> Option<$configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _ref>](&self) -> Option<&$configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _mut>](&mut self) -> Option<&mut $configtypename>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumnameconfig::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }
                )*
            }
        }

        impl $enumname{
            paste!{
                /// Returns the type of the enum config
                pub fn enum_type(&self) -> [<$enumname Type>]{
                    #[allow(unreachable_patterns)]
                    match self{
                        $(
                            $enumname::$enumattribute(_) => [<$enumname Type>]::$enumattribute,
                        )*
                        _ => panic!("Enum not defined for this enum variant!")
                    }
                }
            }

            paste!{
                $(
                    pub fn [<into_ $enumattribute:snake>](self) -> Option<$enumattribute>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumname::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _ref>](&self) -> Option<&$enumattribute>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumname::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }

                    pub fn [<as_ $enumattribute:snake _mut>](&mut self) -> Option<&mut $enumattribute>{
                        #[allow(irrefutable_let_patterns)]
                        if let $enumname::$enumattribute(inner) = self {
                            Some(inner)
                        } else {
                            None
                        }
                    }
                )*
            }
        }

        #[cfg(feature = "gui")]
        impl crate::base::configparsing::ui::UpdateWith<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            fn update_with(&mut self, config: $enumnameconfig){
                match (self,config){
                    $(($enumname::$enumattribute(inner),$enumnameconfig::$enumattribute(enum_config)) => inner.update_with(enum_config) ,)*
                    _ => panic!("Can't update with an incorrect configuration")
                }
            }
        }
    };
}
