use crate::ids::INTO_THE_WILDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Into the Wilds: At the beginning of your upkeep, look at the top card of your library. If it's a land card, you may put it onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INTO_THE_WILDS, "Into the Wilds", "{3}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                filter: ObjectFilter::card_in_library().with_type(Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("At the beginning of your upkeep, look at the top card of your library. If it's a land card, you may put it onto the battlefield."),
    )
}
