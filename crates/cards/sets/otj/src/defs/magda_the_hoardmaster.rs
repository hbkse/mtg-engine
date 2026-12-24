use crate::helpers::*;
use crate::ids::MAGDA_THE_HOARDMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Magda, the Hoardmaster: Whenever you commit a crime, create a tapped Treasure token. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
// Sacrifice three Treasures: Create a 4/4 red Scorpion Dragon creature token with flying and haste. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let treasure = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure"));
    CardDefinition::creature(
        MAGDA_THE_HOARDMASTER,
        "Magda, the Hoardmaster",
        "{1}{R}",
        &["Dwarf", "Berserker"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("otj", token_ids::TREASURE)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever you commit a crime, create a tapped Treasure token. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated_sorcery(
            // Three sacrifices, each a different Treasure.
            vec![treasure(), treasure(), treasure()],
            vec![],
            Effect::create_tokens(token("otj", token_ids::SCORPION_DRAGON), 1),
        )
        .with_text("Sacrifice three Treasures: Create a 4/4 red Scorpion Dragon creature token with flying and haste. Activate only as a sorcery."),
    )
}
