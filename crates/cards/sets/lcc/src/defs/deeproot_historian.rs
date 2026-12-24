use crate::ids::DEEPROOT_HISTORIAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Deeproot Historian: Merfolk and Druid cards in your graveyard have retrace. (You may cast cards with retrace from your graveyard by discarding a land card in addition to paying their other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPROOT_HISTORIAN,
        "Deeproot Historian",
        "{3}{G}",
        &["Merfolk", "Druid"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        // A Merfolk card, a Druid card, or both.
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .subtype("Merfolk")
            .subtype("Druid"),
        ability: Box::new(Ability::retrace()),
    }))
}
