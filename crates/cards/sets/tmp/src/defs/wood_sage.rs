use crate::helpers::*;
use crate::ids::WOOD_SAGE;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Wood Sage: {T}: Choose a creature card name. Reveal the top four cards of your library and put all of them with that name into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOOD_SAGE, "Wood Sage", "{G}{U}", &["Human", "Druid"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCardName(EnterChoiceKind::CreatureCardName),
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(4)),
                    }),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(4),
                        filter: ObjectFilter::card_in_library().chosen_name(),
                        min: u32::MAX,
                        max: u32::MAX,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Graveyard,
                        together: vec![],
                    },
                ]),
            )
            .with_text("{T}: Choose a creature card name. Reveal the top four cards of your library and put all of them with that name into your hand. Put the rest into your graveyard."),
        )
}
