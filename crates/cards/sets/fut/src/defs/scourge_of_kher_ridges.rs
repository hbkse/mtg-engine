use crate::helpers::*;
use crate::ids::SCOURGE_OF_KHER_RIDGES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Scourge of Kher Ridges: Flying
// {1}{R}: This creature deals 2 damage to each creature without flying.
// {5}{R}: This creature deals 6 damage to each other creature with flying.
pub fn card() -> CardDefinition {
    let each = |filter: ObjectFilter, n: i32| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(filter),
        amount: Amount::Fixed(n),
    };
    CardDefinition::creature(
        SCOURGE_OF_KHER_RIDGES,
        "Scourge of Kher Ridges",
        "{6}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            each(ObjectFilter::creature().without_keyword(Keyword::Flying), 2),
        )
        .with_text("{1}{R}: This creature deals 2 damage to each creature without flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{R}")],
            vec![],
            each(
                ObjectFilter::creature()
                    .with_keyword(Keyword::Flying)
                    .other(),
                6,
            ),
        )
        .with_text("{5}{R}: This creature deals 6 damage to each other creature with flying."),
    )
}
