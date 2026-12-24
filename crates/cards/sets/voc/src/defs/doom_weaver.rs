use crate::helpers::*;
use crate::ids::DOOM_WEAVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Doom Weaver: Reach
// Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Doom Weaver is paired with another creature, each of those creatures has "When this creature dies, draw cards equal to its power."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOM_WEAVER,
        "Doom Weaver",
        "{4}{B}{B}",
        &["Spider", "Horror"],
        1,
        8,
    )
    .with_keywords(&[Keyword::Reach])
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        // Rule 603.10a: its power as it last existed on the battlefield.
        Ability::when_dies(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        })
        .with_text("When this creature dies, draw cards equal to its power."),
    ))
}
