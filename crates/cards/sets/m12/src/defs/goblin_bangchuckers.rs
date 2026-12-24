use crate::ids::GOBLIN_BANGCHUCKERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Bangchuckers: {T}: Flip a coin. If you win the flip, this creature deals 2 damage to any target. If you lose the flip, this creature deals 2 damage to itself.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BANGCHUCKERS,
        "Goblin Bangchuckers",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::flip_coin(
                Some(Effect::damage(2, 0)),
                Some(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::attached_self()),
                    amount: Amount::Fixed(2),
                }),
            ),
        )
        .with_text("{T}: Flip a coin. If you win the flip, this creature deals 2 damage to any target. If you lose the flip, this creature deals 2 damage to itself."),
    )
}
