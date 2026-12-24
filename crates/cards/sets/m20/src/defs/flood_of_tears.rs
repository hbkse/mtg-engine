use crate::helpers::*;
use crate::ids::FLOOD_OF_TEARS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Flood of Tears: Return all nonland permanents to their owners' hands. If you return four or more nontoken permanents you control this way, you may put a permanent card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLOOD_OF_TEARS, "Flood of Tears", "{4}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent().not_type(CardType::Land),
            )),
            // Rules 608.2c / 400.7: the permanents returned this way,
            // judged as they last existed (who controlled them then).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Battlefield)
                            .object(ObjectFilter::permanent().you_control().token(false)),
                        window: Window::ThisResolution,
                    },
                    n: 4,
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: permanent_card(FilterZone::Hand),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ]),
    )
}
