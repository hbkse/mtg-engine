use crate::helpers::*;
use crate::ids::URBORG_MINDSUCKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Urborg Mindsucker: {B}, Sacrifice this creature: Target opponent discards a card at random. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_MINDSUCKER,
        "Urborg Mindsucker",
        "{2}{B}",
        &["Horror"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{B}"), Cost::SacrificeThis],
            vec![TargetSpec::opponent()],
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{B}, Sacrifice this creature: Target opponent discards a card at random. Activate only as a sorcery."),
    )
}
