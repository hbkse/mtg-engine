use crate::ids::GRAVEBANE_ZOMBIE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gravebane Zombie: If this creature would die, put it on top of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEBANE_ZOMBIE,
        "Gravebane Zombie",
        "{3}{B}",
        &["Zombie"],
        3,
        2,
    )
    // Rules 614.1a / 113.6: it functions only on the battlefield, so
    // being put into a graveyard is dying.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::PutOnTopOfLibrary,
    }))
}
