use crate::helpers::*;
use crate::ids::KESSIG_DIRE_SWINE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kessig Dire Swine: Delirium — This creature has trample as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KESSIG_DIRE_SWINE,
        "Kessig Dire Swine",
        "{4}{G}{G}",
        &["Boar", "Horror"],
        6,
        6,
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
