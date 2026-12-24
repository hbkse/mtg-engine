use crate::helpers::*;
use crate::ids::SHADOWHEART_DARK_JUSTICIAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Shadowheart, Dark Justiciar: {1}{B}, {T}, Sacrifice another creature: Draw X cards, where X is that creature's power.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
    SHADOWHEART_DARK_JUSTICIAR,
    "Shadowheart, Dark Justiciar",
    "{3}{B}",
    &["Human", "Elf", "Cleric"],
    3,
    4,
)
.legendary()
.with_keywords(&[Keyword::ChooseABackground])
.with_ability(
    Ability::activated(
        vec![
            mana("{1}{B}"),
            Cost::Tap,
            Cost::SacrificeMatching(creatures_you_control().other()),
        ],
        vec![],
        // Rule 608.2h: its power as it last existed on the battlefield.
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Quantity {
                of: Objects::PermanentsPaidForCost,
                what: Quantity::Power,
            },
        },
    )
    .with_text("{1}{B}, {T}, Sacrifice another creature: Draw X cards, where X is that creature's power."),
)
}
