use crate::ids::CARETAKERS_TALENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Caretaker's Talent: Whenever one or more tokens you control enter, draw a card. This ability triggers only once each turn.
// {W}: Level 2
// When this Class becomes level 2, create a token that's a copy of target token you control.
// {3}{W}: Level 3
// Creature tokens you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::class(CARETAKERS_TALENT, "Caretaker's Talent", "{2}{W}")
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Entered)
                        .object(ObjectFilter::permanent().you_control().token(true)),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever one or more tokens you control enter, draw a card. This ability triggers only once each turn."),
        )
        .class_level(
            2,
            "{W}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(2),
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().you_control().token(true),
                    )],
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Target(0),
                        count: 1.into(),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
},
                )
                .with_text("When this Class becomes level 2, create a token that's a copy of target token you control."),
            ],
        )
        .class_level(
            3,
            "{3}{W}",
            vec![Ability::anthem(
                ObjectFilter::creature().you_control().token(true),
                2,
                2,
            )],
        )
}
