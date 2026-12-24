use crate::helpers::*;
use crate::ids::SAKASHIMAS_STUDENT;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sakashima's Student: Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// You may have this creature enter as a copy of any creature on the battlefield, except it's a Ninja in addition to its other creature types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAKASHIMAS_STUDENT,
        "Sakashima's Student",
        "{2}{U}{U}",
        &["Human", "Ninja"],
        0,
        0,
    )
    .with_ability(Ability::ninjutsu("{1}{U}"))
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_subtypes: strings(&["Ninja"]),
            ..Default::default()
        },
        then: None,
    }))
}
