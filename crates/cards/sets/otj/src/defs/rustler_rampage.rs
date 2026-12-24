use crate::ids::RUSTLER_RAMPAGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rustler Rampage: Spree (Choose one or more additional costs.)
// + {1} — Untap all creatures target player controls.
// + {1} — Target creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUSTLER_RAMPAGE, "Rustler Rampage", "{W}").spree(vec![
        (
            "{1}",
            vec![TargetSpec::player()],
            Effect::Untap(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            )),
        ),
        (
            "{1}",
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        ),
    ])
}
