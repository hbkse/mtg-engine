use crate::helpers::*;
use crate::ids::MERIAS_OUTRIDER;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};

// Meria's Outrider: Reach
// Domain — When this creature enters, it deals damage to each opponent equal to the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERIAS_OUTRIDER,
        "Meria's Outrider",
        "{4}{R}",
        &["Elf", "Archer"],
        4,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: domain(),
        })
        .with_text("Domain — When this creature enters, it deals damage to each opponent equal to the number of basic land types among lands you control."),
    )
}
