use crate::helpers::*;
use crate::ids::ANAX_AND_CYMEDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Anax and Cymede: First strike, vigilance
// Heroic — Whenever you cast a spell that targets Anax and Cymede, creatures you control get +1/+1 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANAX_AND_CYMEDE,
        "Anax and Cymede",
        "{1}{R}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            ]),
        )
        .with_text("Heroic — Whenever you cast a spell that targets Anax and Cymede, creatures you control get +1/+1 and gain trample until end of turn."),
    )
}
