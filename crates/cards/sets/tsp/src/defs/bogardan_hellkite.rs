use crate::ids::BOGARDAN_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bogardan Hellkite: Flash
// Flying
// When this creature enters, it deals 5 damage divided as you choose among any number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGARDAN_HELLKITE,
        "Bogardan Hellkite",
        "{6}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target().divided(5)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("When this creature enters, it deals 5 damage divided as you choose among any number of targets."),
    )
}
