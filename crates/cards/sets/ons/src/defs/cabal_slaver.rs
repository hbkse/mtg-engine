use crate::helpers::*;
use crate::ids::CABAL_SLAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cabal Slaver: Whenever a Goblin deals combat damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_SLAVER,
        "Cabal Slaver",
        "{2}{B}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                of_type("Goblin"),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever a Goblin deals combat damage to a player, that player discards a card.",
        ),
    )
}
