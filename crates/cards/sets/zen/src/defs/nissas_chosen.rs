use crate::ids::NISSAS_CHOSEN;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nissa's Chosen: If this creature would die, put it on the bottom of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NISSAS_CHOSEN,
        "Nissa's Chosen",
        "{G}{G}",
        &["Elf", "Warrior"],
        2,
        3,
    )
    // Rules 614.1a / 700.4: dying is going from the battlefield to a
    // graveyard (the filter's zone), not a discard.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::PutOnBottomOfLibrary,
    }))
}
