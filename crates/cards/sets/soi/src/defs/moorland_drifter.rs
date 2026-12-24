use crate::helpers::*;
use crate::ids::MOORLAND_DRIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Moorland Drifter: Delirium — This creature has flying as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOORLAND_DRIFTER,
        "Moorland Drifter",
        "{1}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
