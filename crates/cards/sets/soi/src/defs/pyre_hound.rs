use crate::helpers::*;
use crate::ids::PYRE_HOUND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Pyre Hound: Trample
// Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYRE_HOUND,
        "Pyre Hound",
        "{3}{R}",
        &["Elemental", "Dog"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text(
            "Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.",
        ),
    )
}
