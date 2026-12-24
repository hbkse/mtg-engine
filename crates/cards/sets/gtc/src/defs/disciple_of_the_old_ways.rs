use crate::helpers::*;
use crate::ids::DISCIPLE_OF_THE_OLD_WAYS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Disciple of the Old Ways: {R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_THE_OLD_WAYS,
        "Disciple of the Old Ways",
        "{1}{G}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{R}: This creature gains first strike until end of turn."),
    )
}
