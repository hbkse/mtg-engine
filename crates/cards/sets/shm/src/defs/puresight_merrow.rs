use crate::helpers::*;
use crate::ids::PURESIGHT_MERROW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Puresight Merrow: {W/U}, {Q}: Look at the top card of your library. You may exile that card. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURESIGHT_MERROW,
        "Puresight Merrow",
        "{W/U}{W/U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/U}"), Cost::Untap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{W/U}, {Q}: Look at the top card of your library. You may exile that card."),
    )
}
