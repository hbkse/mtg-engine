use crate::ids::THUNDER_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thunder Dragon: Flying
// When this creature enters, it deals 3 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDER_DRAGON,
        "Thunder Dragon",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters, it deals 3 damage to each creature without flying."),
    )
}
