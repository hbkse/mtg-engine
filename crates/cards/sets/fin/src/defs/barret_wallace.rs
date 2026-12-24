use crate::helpers::*;
use crate::ids::BARRET_WALLACE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};

// Barret Wallace: Reach
// Whenever Barret Wallace attacks, it deals damage equal to the number of equipped creatures you control to defending player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRET_WALLACE,
        "Barret Wallace",
        "{3}{R}",
        &["Human", "Rebel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::DefendingPlayer),
                amount: count(creatures_you_control().equipped(true)),
            },
        )
        .with_text("Whenever Barret Wallace attacks, it deals damage equal to the number of equipped creatures you control to defending player."),
    )
}
