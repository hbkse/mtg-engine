use crate::ids::THE_MASAMUNE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Masamune: As long as equipped creature is attacking, it has first strike and must be blocked if able.
// Equipped creature has "If a creature dying causes a triggered ability of this creature or an emblem you own to trigger, that ability triggers an additional time."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THE_MASAMUNE, "The Masamune", "{3}", "{2}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached().attacking(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached().attacking(),
            restriction: Restriction::must_be_blocked_if_able(),
        }))
        // Rule 603.2d.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Static(
                StaticAbility::triggers_additional_time_caused_by(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::emblem().you_own(),
                    ]),
                    EventFilter::dies(ObjectFilter::creature()),
                ),
            )),
        }))
}
