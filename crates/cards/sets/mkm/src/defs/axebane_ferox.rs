use crate::ids::AXEBANE_FEROX;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, Haste},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ResolutionCost;

// Axebane Ferox: Deathtouch, haste
// Ward—Collect evidence 4. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player exiles cards with total mana value 4 or greater from their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXEBANE_FEROX,
        "Axebane Ferox",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Deathtouch, Haste])
    // Rules 702.21a / 701.59a.
    .with_ability(Ability::ward_with(
        ResolutionCost::collect_evidence(4),
        "Collect evidence 4",
    ))
}
