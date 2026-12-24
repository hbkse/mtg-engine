use crate::helpers::*;
use crate::ids::GHOST_SPIDER_GWEN_STACY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ghost-Spider, Gwen Stacy: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever Ghost-Spider attacks, she deals X damage to defending player, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_SPIDER_GWEN_STACY,
        "Ghost-Spider, Gwen Stacy",
        "{3}{R}{R}",
        &["Spider", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_attacks(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::DefendingPlayer),
            amount: count(ObjectFilter::creature().attacking()),
        })
        .with_text("Whenever Ghost-Spider attacks, she deals X damage to defending player, where X is the number of attacking creatures."),
    )
}
