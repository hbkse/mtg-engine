use crate::ids::ONAKKE_JAVELINEER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Onakke Javelineer: Reach
// {T}: This creature deals 2 damage to target player or battle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONAKKE_JAVELINEER,
        "Onakke Javelineer",
        "{4}{R}",
        &["Ogre", "Spirit"],
        5,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Any),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Battle)),
            ]))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{T}: This creature deals 2 damage to target player or battle."),
    )
}
