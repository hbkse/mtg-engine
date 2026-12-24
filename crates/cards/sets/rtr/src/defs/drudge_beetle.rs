use crate::ids::DRUDGE_BEETLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Drudge Beetle: Scavenge {5}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRUDGE_BEETLE, "Drudge Beetle", "{1}{G}", &["Insect"], 2, 2)
        .with_ability(Ability::scavenge("{5}{G}"))
}
