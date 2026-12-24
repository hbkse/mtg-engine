use crate::ids::UNDERCOVER_OPERATIVE;
use mtg_engine_core::ability::{Ability, CopyCountersIf, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Undercover Operative: You may have this creature enter as a copy of any creature on the battlefield, except it enters with a shield counter on it if you control that creature. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCOVER_OPERATIVE,
        "Undercover Operative",
        "{2}{U}{U}",
        &["Shapeshifter", "Rogue"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            // Rule 707.9e: an additional effect, judged on the copied
            // creature.
            counters_if: vec![(
                CopyCountersIf::Copied(ObjectFilter::creature().you_control()),
                CounterKind::shield(),
                1,
            )],
            ..Default::default()
        },
        then: None,
    }))
}
