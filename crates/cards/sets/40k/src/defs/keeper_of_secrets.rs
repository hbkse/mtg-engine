use crate::ids::KEEPER_OF_SECRETS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keeper of Secrets: First strike, haste
// Symphony of Pain — Whenever you cast a spell from anywhere other than your hand, this creature deals damage equal to that spell's mana value to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_SECRETS,
        "Keeper of Secrets",
        "{5}{R}",
        &["Demon"],
        6,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_cast_from_hand()),
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Symphony of Pain — Whenever you cast a spell from anywhere other than your hand, this creature deals damage equal to that spell's mana value to target opponent."),
    )
}
