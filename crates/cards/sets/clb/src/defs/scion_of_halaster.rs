use crate::helpers::*;
use crate::ids::SCION_OF_HALASTER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Scion of Halaster: Commander creatures you own have "The first time you would draw a card each turn, instead look at the top two cards of your library. Put one of them into your graveyard and the other back on top of your library. Then draw a card."
pub fn card() -> CardDefinition {
    // Rules 614.1a / 614.5: the draw the replacement ends with isn't replaced
    // by it again.
    background(SCION_OF_HALASTER, "Scion of Halaster", "{1}{B}").with_ability(
        commander_creatures_have(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::Not(Box::new(Condition::happened_this_turn(
                    EventFilter::drew(Who::You),
                )))),
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::draw(1),
            ]))),
        })),
    )
}
