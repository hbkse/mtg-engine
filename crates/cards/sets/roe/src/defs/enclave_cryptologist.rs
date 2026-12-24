use crate::helpers::*;
use crate::ids::ENCLAVE_CRYPTOLOGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Enclave Cryptologist: Level up {1}{U} ({1}{U}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-2
// 0/1
// {T}: Draw a card, then discard a card.
// LEVEL 3+
// 0/1
// {T}: Draw a card.
pub fn card() -> CardDefinition {
    let looting = Ability::activated(vec![Cost::Tap], vec![], loot())
        .with_text("{T}: Draw a card, then discard a card.");
    let drawing =
        Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1)).with_text("{T}: Draw a card.");
    CardDefinition::creature(
        ENCLAVE_CRYPTOLOGIST,
        "Enclave Cryptologist",
        "{U}",
        &["Merfolk", "Wizard"],
        0,
        1,
    )
    .with_ability(Ability::level_up("{1}{U}"))
    .level_band(1, Some(2), 0, 1, vec![looting])
    .level_band(3, None, 0, 1, vec![drawing])
}
