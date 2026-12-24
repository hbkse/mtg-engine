use crate::helpers::*;
use crate::ids::SKITTERING_HEARTSTOPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Skittering Heartstopper: {B}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERING_HEARTSTOPPER,
        "Skittering Heartstopper",
        "{B}",
        &["Insect"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{B}: This creature gains deathtouch until end of turn."),
    )
}
