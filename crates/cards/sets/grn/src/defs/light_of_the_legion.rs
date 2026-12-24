use crate::helpers::*;
use crate::ids::LIGHT_OF_THE_LEGION;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;

// Light of the Legion: Flying
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// When this creature dies, put a +1/+1 counter on each white creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHT_OF_THE_LEGION,
        "Light of the Legion",
        "{4}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::when_dies(plus_one_counter(Objects::Matching(
            creatures_you_control().color(Color::White),
        )))
        .with_text(
            "When this creature dies, put a +1/+1 counter on each white creature you control.",
        ),
    )
}
