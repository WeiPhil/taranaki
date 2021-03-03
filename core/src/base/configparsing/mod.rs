pub mod variants;

/// TODO: niceer explanation, examples
///
/// Create a configuration structure for a given struct.
/// The given struct must have a new constructor taking as a single argument the configuration structure  
#[macro_export]
macro_rules! gen_struct_config {
    // Anonymous struct
    ( $configstructname:ident for $structname:ident,  { $(#[$serdemetas:meta]),* $typename:ty = $defaultvalue:expr }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname( $(#[$serdemetas])* $typename);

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
    // Struct without any member
    ( $configstructname:ident for $structname:ident) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname;

        impl $configstructname {
            pub fn new() -> $configstructname {
                $configstructname {}
            }
        }

        impl Default for $configstructname {
            fn default() -> $configstructname {
                $configstructname {}
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(_config: $configstructname) -> $structname {
                $structname {}
            }
        }

    };
    // General case
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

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
        }

        impl $configstructname {
            pub fn new( $( $param : $typename ),* ) -> Self {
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
                $structname::new(config)
            }
        }
    };
    // General case with custom output for constructor
    ( $configstructname:ident for $structname:ident -> $outputtype:ty,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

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
        }

        impl $configstructname {
            pub fn new( $( $param : $typename ),* ) -> Self {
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
                $structname::new(config)
            }
        }

        impl From<$configstructname> for $outputtype {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $outputtype {
                $structname::new(config)
            }
        }
    };
    // Variants without any associated struct
    // Anonymous struct without associated struct
    ( $configstructname:ident,  { $(#[$serdemetas:meta]),* $typename:ty = $defaultvalue:expr }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname( $(#[$serdemetas])* $typename);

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

    };
    // Struct without any member and without associated struct
    ( $configstructname:ident) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname;

        impl $configstructname {
            pub fn new() -> Self {
                $configstructname {}
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {}
            }
        }
    };
    // General case without associated struct
    ( $configstructname:ident,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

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
        }

        impl $configstructname {
            #[allow(dead_code)] // Not all config struct necesarly need this
            pub fn new( $( $param : $typename ),* ) -> Self {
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
    };
}

/// Create a configuration structure for a given struct.
/// The given struct must have all the corresponding fields (either as configs or identical) in the `new` constructor.
/// Conversion from configuration structures are automatically performed when needed (e.g TextureConfig -> Texture)
/// Note that this cannot be used for container types (e.g. Option<>, Arc<>, etc..), `gen_struct_config` should be used in place.
#[macro_export]
macro_rules! gen_struct_config_with_attributes {
    // Anonymous struct
    ( $configstructname:ident for $structname:ident,  { $(#[$serdemetas:meta]),* $typename:ty = $defaultvalue:expr } ) => {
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
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty = $defaultvalue:expr ),* $(,)? }  ) => {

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
    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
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

    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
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
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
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
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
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

#[macro_export]
macro_rules! gen_enum_config_untagged {
    // For enumarated enums (not holding any inner type)
    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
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

    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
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
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute,
            )*
        }
    };
    // without an associated enum
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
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
