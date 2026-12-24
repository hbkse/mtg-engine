use crate::helpers::*;
use crate::ids::AEVE_PROGENITOR_OOZE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Aeve, Progenitor Ooze: Storm (When you cast this spell, copy it for each spell cast before it this turn. Copies become tokens.)
// Aeve isn't legendary if it's a token.
// Aeve enters with a +1/+1 counter on it for each other Ooze you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AEVE_PROGENITOR_OOZE,
        "Aeve, Progenitor Ooze",
        "{2}{G}{G}{G}",
        &["Ooze"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::storm())
    // Rule 205.4a: only the supertype is lost.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached_self().token(true),
        changes: CharacteristicChanges {
            lose_supertypes: vec![Supertype::Legendary],
            ..Default::default()
        },
    }))
    // Rule 614.1c: counted as it enters. An Ooze is any permanent with that subtype.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(
            ObjectFilter::permanent()
                .subtype("Ooze")
                .you_control()
                .other(),
        ),
        condition: None,
    }))
}
