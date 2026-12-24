use crate::ids::GLISSA_HERALD_OF_PREDATION;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, FirstStrike},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Glissa, Herald of Predation: At the beginning of combat on your turn, choose one —
// • Incubate 2 twice. (To incubate 2, create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// • Transform all Incubator tokens you control.
// • Phyrexians you control gain first strike and deathtouch until end of turn.
pub fn card() -> CardDefinition {
    let incubators = || {
        ObjectFilter::permanent()
            .subtype("Incubator")
            .token(true)
            .you_control()
    };
    let phyrexians = || ObjectFilter::permanent().subtype("Phyrexian").you_control();
    CardDefinition::creature(
        GLISSA_HERALD_OF_PREDATION,
        "Glissa, Herald of Predation",
        "{3}{B}{G}",
        &["Phyrexian", "Zombie", "Elf"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            vec![
                (
                    vec![],
                    Effect::Repeat {
                        times: Amount::Fixed(2),
                        effect: Box::new(Effect::incubate(Amount::Fixed(2))),
                    },
                ),
                (vec![], Effect::Transform(Objects::Matching(incubators()))),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Matching(phyrexians()), FirstStrike),
                        Effect::gain_keyword(Objects::Matching(phyrexians()), Deathtouch),
                    ]),
                ),
            ],
            false,
        )
        .with_text("At the beginning of combat on your turn, choose one —\n• Incubate 2 twice. (To incubate 2, create an Incubator token with two +1/+1 counters on it and \"{2}: Transform this token.\" It transforms into a 0/0 Phyrexian artifact creature.)\n• Transform all Incubator tokens you control.\n• Phyrexians you control gain first strike and deathtouch until end of turn."),
    )
}
