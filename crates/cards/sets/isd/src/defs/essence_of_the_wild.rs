use crate::helpers::*;
use crate::ids::ESSENCE_OF_THE_WILD;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Essence of the Wild: Creatures you control enter as a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESSENCE_OF_THE_WILD,
        "Essence of the Wild",
        "{3}{G}{G}{G}",
        &["Avatar"],
        6,
        6,
    )
    // Rules 614.1c / 707.5: its copiable values; the entering creature's
    // own "enters" abilities aren't there to trigger.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Enters {
            what: creatures_you_control(),
        },
        instead: Instead::EnterAsCopyOf(ObjectFilter::attached_self()),
    }))
}
