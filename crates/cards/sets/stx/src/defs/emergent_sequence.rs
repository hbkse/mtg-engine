use crate::helpers::*;
use crate::ids::EMERGENT_SEQUENCE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Emergent Sequence: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. That land becomes a 0/0 green and blue Fractal creature that's still a land. Put a +1/+1 counter on it for each land you had enter the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMERGENT_SEQUENCE, "Emergent Sequence", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::BattlefieldTapped,
            )
            .named("found"),
            Effect::Continuous {
                what: Objects::named("found"),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: strings(&["Fractal"]),
                    set_colors: Some(vec![Color::Green, Color::Blue]),
                    set_base_pt: Some((0, 0)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
            Effect::PutCounters {
                on: Objects::named("found"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::CountEvents {
                    event: EventFilter::new(EventKind::Entered)
                        .object(ObjectFilter::permanent().with_type(CardType::Land))
                        .with(EventPredicate::ControlledThen(Who::You)),
                    window: Window::ThisTurn,
                },
            },
        ]),
    )
}
