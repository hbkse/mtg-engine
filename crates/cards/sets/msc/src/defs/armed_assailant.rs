use crate::helpers::*;
use crate::ids::ARMED_ASSAILANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Armed Assailant: Deathtouch
// As long as this creature is equipped, it gets +2/+0 and has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    let equipped = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().equipped(true),
    };
    CardDefinition::creature(
        ARMED_ASSAILANT,
        "Armed Assailant",
        "{2}{B}",
        &["Human", "Villain"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(self_static(
        equipped(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        equipped(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
