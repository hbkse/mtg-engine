use crate::helpers::*;
use crate::ids::PHERES_BAND_TROMPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Pheres-Band Tromper: Inspired — Whenever this creature becomes untapped, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHERES_BAND_TROMPER,
        "Pheres-Band Tromper",
        "{3}{G}",
        &["Centaur", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Inspired — Whenever this creature becomes untapped, put a +1/+1 counter on it.",
        ),
    )
}
