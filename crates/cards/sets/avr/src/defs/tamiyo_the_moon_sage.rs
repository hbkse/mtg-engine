use crate::helpers::*;
use crate::ids::TAMIYO_THE_MOON_SAGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tamiyo, the Moon Sage: +1: Tap target permanent. It doesn't untap during its controller's next untap step.
// −2: Draw a card for each tapped creature target player controls.
// −8: You get an emblem with "You have no maximum hand size" and "Whenever a card is put into your graveyard from anywhere, you may return it to your hand."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(TAMIYO_THE_MOON_SAGE, "Tamiyo, the Moon Sage", "{3}{U}{U}", "Tamiyo", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]),
            )
            .with_text("+1: Tap target permanent. It doesn't untap during its controller's next untap step."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(
                        ObjectFilter::creature()
                            .tapped(true)
                            .controlled_by_target(0),
                    ),
                },
            )
            .with_text("−2: Draw a card for each tapped creature target player controls."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![
                        Ability::Static(StaticAbility::NoMaximumHandSize),
                        Ability::triggered(
                            Trigger::On(
                                EventFilter::new(EventKind::ZoneChange)
                                    .to(FilterZone::Graveyard)
                                    .object(
                                        ObjectFilter::in_zone(FilterZone::Any)
                                            .you_own()
                                            .token(false),
                                    ),
                            ),
                            vec![],
                            Effect::Optional {
                                effect: Box::new(Effect::ReturnToHand(Objects::Triggering)),
                            },
                        )
                        .with_text("Whenever a card is put into your graveyard from anywhere, you may return it to your hand."),
                    ],
                },
            )
            .with_text("−8: You get an emblem with \"You have no maximum hand size\" and \"Whenever a card is put into your graveyard from anywhere, you may return it to your hand.\""),
        )
}
