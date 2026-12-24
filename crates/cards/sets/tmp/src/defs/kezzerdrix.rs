use crate::helpers::*;
use crate::ids::KEZZERDRIX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};

// Kezzerdrix: First strike
// At the beginning of your upkeep, if your opponents control no creatures, this creature deals 4 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEZZERDRIX,
        "Kezzerdrix",
        "{2}{B}{B}",
        &["Rabbit", "Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(one_exists(opponents_creatures()))),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(4),
            },
        )
        .with_text("At the beginning of your upkeep, if your opponents control no creatures, this creature deals 4 damage to you."),
    )
}
