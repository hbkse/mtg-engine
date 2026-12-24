use crate::helpers::*;
use crate::ids::WATCHFUL_RADSTAG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Watchful Radstag: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// Whenever this creature evolves, create a token that's a copy of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHFUL_RADSTAG,
        "Watchful Radstag",
        "{2}{G}",
        &["Elk", "Mutant"],
        2,
        2,
    )
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::triggered(
            Trigger::evolves(),
            vec![],
            token_copy(Objects::This, Default::default()),
        )
        .with_text("Whenever this creature evolves, create a token that's a copy of it."),
    )
}
