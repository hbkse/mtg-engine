use crate::ids::KITESAIL_APPRENTICE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kitesail Apprentice: As long as this creature is equipped, it gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    let equipped = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().equipped(true),
    };
    CardDefinition::creature(
        KITESAIL_APPRENTICE,
        "Kitesail Apprentice",
        "{W}",
        &["Kor", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        equipped(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        equipped(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
