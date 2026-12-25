//! The card suite's tests of the cards of the sets whose code starts with s:
//! one module per set and colour, `cards_<set>_<colour>` (each card's
//! behaviour). One of the card suite's binaries, which
//! `scripts/card_test_groups.py` lists; a new test file goes in the one
//! whose range holds its set's code (`card_test_groups.py sync` adds it).
//!
//! Run some of them with filters (a file is `<file>::`, a test its name):
//! `cargo test --test cards_s -- <file>:: <name> ...`.

/// The shared harness (`crates/testing/src/lib.rs`).
mod common {
    pub use mtg_engine_testing::*;
}

mod cards_scg_black;
mod cards_scg_blue;
mod cards_scg_colorless;
mod cards_scg_green;
mod cards_scg_multicolor;
mod cards_scg_red;
mod cards_scg_white;
mod cards_shm_black;
mod cards_shm_blue;
mod cards_shm_colorless;
mod cards_shm_green;
mod cards_shm_lands;
mod cards_shm_multicolor;
mod cards_shm_red;
mod cards_shm_white;
mod cards_slc_multicolor;
mod cards_sld_black;
mod cards_sld_blue;
mod cards_sld_colorless;
mod cards_sld_green;
mod cards_sld_lands;
mod cards_sld_multicolor;
mod cards_sld_red;
mod cards_sld_white;
mod cards_snc_black;
mod cards_snc_blue;
mod cards_snc_colorless;
mod cards_snc_green;
mod cards_snc_lands;
mod cards_snc_multicolor;
mod cards_snc_red;
mod cards_snc_white;
mod cards_soc_black;
mod cards_soc_blue;
mod cards_soc_colorless;
mod cards_soc_green;
mod cards_soc_lands;
mod cards_soc_multicolor;
mod cards_soc_red;
mod cards_soc_white;
mod cards_soi_black;
mod cards_soi_blue;
mod cards_soi_colorless;
mod cards_soi_green;
mod cards_soi_lands;
mod cards_soi_multicolor;
mod cards_soi_red;
mod cards_soi_white;
mod cards_sok_black;
mod cards_sok_blue;
mod cards_sok_green;
mod cards_sok_red;
mod cards_sok_white;
mod cards_som_black;
mod cards_som_blue;
mod cards_som_colorless;
mod cards_som_green;
mod cards_som_multicolor;
mod cards_som_red;
mod cards_som_white;
mod cards_sos_black;
mod cards_sos_blue;
mod cards_sos_colorless;
mod cards_sos_green;
mod cards_sos_lands;
mod cards_sos_multicolor;
mod cards_sos_red;
mod cards_sos_white;
mod cards_spe_black;
mod cards_spe_blue;
mod cards_spe_green;
mod cards_spe_multicolor;
mod cards_spe_red;
mod cards_spe_white;
mod cards_spm_black;
mod cards_spm_blue;
mod cards_spm_colorless;
mod cards_spm_green;
mod cards_spm_lands;
mod cards_spm_multicolor;
mod cards_spm_red;
mod cards_spm_white;
mod cards_sth_black;
mod cards_sth_blue;
mod cards_sth_colorless;
mod cards_sth_green;
mod cards_sth_red;
mod cards_sth_white;
mod cards_stx_black;
mod cards_stx_blue;
mod cards_stx_colorless;
mod cards_stx_green;
mod cards_stx_lands;
mod cards_stx_multicolor;
mod cards_stx_red;
mod cards_stx_white;
