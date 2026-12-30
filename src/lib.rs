//! The `vst3` crate provides Rust bindings for the VST 3 API, generated from the original C++
//! headers. Abstractions are provided for manipulating COM objects and implementing COM interfaces
//! from Rust. Beyond that, however, these bindings are unsafe, and no attempt is made to abstract
//! over the VST 3 API itself.
//!
//! # Bindings
//!
//! Generated bindings are primarily located in the [`Steinberg`] module. In addition to the COM
//! interfaces, bindings include struct definitions, type aliases, constants, and enums. The module
//! structure of the bindings mirrors the namespace structure of the original headers, with minor
//! differences where necessary (e.g., definitions which are nested inside a C++ type `SomeType`
//! will be found inside a `SomeType_` module in the generated bindings).
//!
//! For each COM interface `IInterface` in the C++ headers, the bindings include a corresponding
//! Rust type `IInterface`, a virtual table struct `IInterfaceVtbl`, and traits for calling
//! (`IInterfaceTrait`) and implementing (`IInterfaceImpl`) its methods, except for `FUnknown`.
//! For interfaces with only unsafe methods and no generated base trait, the latter is an alias.
//! Each `IInterface` type also implements the [`Interface`] trait, which holds an associated
//! constant [`Interface::IID`] specifying the GUID corresponding to that interface.
//!
//! # Interacting with COM objects
//!
//! The [`ComPtr`] and [`ComRef`] smart pointers are provided for interacting with COM objects.
//! These types make it safer and more convenient to call methods, cast between interfaces, and
//! manage reference counts. Calls through `IInterfaceTrait` are always unsafe, even for methods
//! with no arguments.
//!
//! For an overview of how to properly manage ownership and reference counts using [`ComPtr`] and
//! [`ComRef`], see the [`com-scrape-types` documentation](com_scrape_types#reference-counting).
//!
//! # Implementing COM interfaces from Rust
//!
//! Define a COM class with [`Class`] and the generated `IInterfaceImpl` traits, then instantiate
//! it using [`ComWrapper`]. Methods taking only numbers, booleans, enums or no arguments besides
//! `&self` are safe on the Rust implementation. They must be sound for any input, even outside
//! the usual VST 3 call sequence. Returning a raw pointer does not make it safe to dereference.
//!
//! ```
//! # use vst3::{*, Steinberg::*};
//! struct MyClass;
//!
//! impl Class for MyClass {
//!     type Interfaces = (IPluginBase,);
//! }
//!
//! impl IPluginBaseImpl for MyClass {
//!     unsafe fn initialize(&self, context: *mut FUnknown) -> tresult {
//!         kResultOk
//!     }
//!
//!     fn terminate(&self) -> tresult {
//!         kResultOk
//!     }
//! }
//!
//! let my_obj = ComWrapper::new(MyClass);
//! let ptr = my_obj.to_com_ptr::<IPluginBase>().unwrap();
//! assert_eq!(my_obj.terminate(), kResultOk);
//! ```
//!
//! Calling the same method through a smart pointer still requires `unsafe`:
//!
//! ```compile_fail,E0133
//! # use vst3::{*, Steinberg::*};
//! fn terminate(ptr: &ComPtr<IPluginBase>) {
//!     ptr.terminate();
//! }
//! ```
//!
//! For more detail on implementing COM interfaces from Rust, see the
//! [`com-scrape-types` documentation](com_scrape_types#implementing-com-interfaces-from-rust).

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

pub use com_scrape_types;
pub use com_scrape_types::{Class, ComPtr, ComRef, ComWrapper, Interface};

mod support;

pub use support::uid;

#[rustfmt::skip]
mod bindings;

pub use bindings::*;
