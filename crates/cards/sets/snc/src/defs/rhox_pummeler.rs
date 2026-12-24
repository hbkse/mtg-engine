use crate::ids::RHOX_PUMMELER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rhox Pummeler: This creature enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// This creature has trample as long as it has a shield counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_PUMMELER,
        "Rhox Pummeler",
        "{5}{G}",
        &["Rhino", "Soldier"],
        6,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().with_counter(CounterKind::shield()),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
