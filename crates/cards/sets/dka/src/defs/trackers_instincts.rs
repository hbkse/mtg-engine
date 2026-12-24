use crate::ids::TRACKERS_INSTINCTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Tracker's Instincts: Reveal the top four cards of your library. Put a creature card from among them into your hand and the rest into your graveyard.
// Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRACKERS_INSTINCTS, "Tracker's Instincts", "{1}{G}")
        .with_ability(Ability::flashback("{2}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(4)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]),
        )
}
