use crate::ids::COVETED_FALCON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Coveted Falcon: Flying
// Whenever this creature attacks, gain control of target permanent you own but don't control.
// Disguise {1}{U}
// When this creature is turned face up, target opponent gains control of any number of target permanents you control. Draw a card for each one they gained control of this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COVETED_FALCON, "Coveted Falcon", "{1}{U}{U}", &["Bird"], 1, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .you_own()
                        .with(!Predicate::Controller(ControllerFilter::You)),
                )],
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("Whenever this creature attacks, gain control of target permanent you own but don't control."),
        )
        .with_ability(Ability::disguise("{1}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![
                    TargetSpec::opponent(),
                    TargetSpec::object(ObjectFilter::permanent().you_control()).any_number(),
                ],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::EachTarget,
                        player: PlayerRef::Target(0),
                        until_end_of_turn: false,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::CountEvents {
                            event: EventFilter::new(EventKind::ControlChanged),
                            window: Window::ThisResolution,
                        },
                    },
                ]),
            )
            .with_text("When this creature is turned face up, target opponent gains control of any number of target permanents you control. Draw a card for each one they gained control of this way."),
        )
}
