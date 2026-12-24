use crate::helpers::*;
use crate::ids::ELECTRIC_SEAWEED;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Electric Seaweed: Defender, haste
// When this creature enters, until end of turn, whenever another creature dies, this creature deals 1 damage to each non-Wall creature.
// {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELECTRIC_SEAWEED,
        "Electric Seaweed",
        "{2}{R}{R}",
        &["Plant", "Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Haste])
    .with_ability(
        // Rule 603.7b: a delayed triggered ability that triggers each
        // time another creature dies, until the turn ends.
        Ability::when_enters(Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(ObjectFilter::creature().other()))),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().not_subtype("Wall")),
                amount: Amount::Fixed(1),
            },
        ))
        .with_text("When this creature enters, until end of turn, whenever another creature dies, this creature deals 1 damage to each non-Wall creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
}
