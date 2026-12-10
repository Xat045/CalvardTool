//! Library of CalvardTool and CalvardCompare: the calvard module (game formats, jobs, comparison), pack (the encrypted data.dat), lang (interface language), error_log (run log).
//!
//! Библиотека CalvardTool и CalvardCompare: модуль calvard (форматы игр, задания, сверка), pack (зашифрованный data.dat), lang (язык интерфейса), error_log (журнал запусков).

pub mod calvard;
pub mod crash;
pub mod error_log;
pub mod pack;
pub mod lang;
pub mod ttf_glyphs;

#[cfg(not(feature = "dhat-heap"))]
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;
#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;
