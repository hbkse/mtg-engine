use crate::ids::VINCENT_VALENTINE_GALIAN_BEAST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vincent Valentine: Whenever a creature an opponent controls dies, put a number of +1/+1 counters on Vincent Valentine equal to that creature's power.
// Whenever Vincent Valentine attacks, you may transform it.
// // Galian Beast: Trample, lifelink
// When Galian Beast dies, return it to the battlefield tapped (front face up).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINCENT_VALENTINE_GALIAN_BEAST,
        "Vincent Valentine",
        "{2}{B}{B}",
        &["Assassin"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            // Rule 608.2h: the dying creature's power as it last existed.
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever a creature an opponent controls dies, put a number of +1/+1 counters on Vincent Valentine equal to that creature's power."),
    )
    .with_ability(
        Ability::when_attacks(Effect::Optional {
            effect: Box::new(Effect::Transform(Objects::This)),
        })
        .with_text("Whenever Vincent Valentine attacks, you may transform it."),
    )
    .with_back_face(
        CardDefinition::creature(
            VINCENT_VALENTINE_GALIAN_BEAST,
            "Galian Beast",
            "",
            &["Werewolf", "Beast"],
            3,
            2,
        )
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Trample, Lifelink])
        .with_ability(
            // A card in a graveyard is front face up (rule 712.11).
            Ability::when_dies(Effect::PutOntoBattlefield {
                what: Objects::This,
                // Rule 110.2a: whoever controls the ability.
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            })
            .with_text("When Galian Beast dies, return it to the battlefield tapped (front face up)."),
        ),
    )
}
