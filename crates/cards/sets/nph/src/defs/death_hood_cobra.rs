use crate::helpers::*;
use crate::ids::DEATH_HOOD_COBRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Death-Hood Cobra: {1}{G}: This creature gains reach until end of turn.
// {1}{G}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATH_HOOD_COBRA,
        "Death-Hood Cobra",
        "{1}{G}",
        &["Phyrexian", "Snake"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Reach),
        )
        .with_text("{1}{G}: This creature gains reach until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{1}{G}: This creature gains deathtouch until end of turn."),
    )
}
