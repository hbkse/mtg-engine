use crate::helpers::*;
use crate::ids::DEATHBRINGER_LIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Deathbringer Liege: Other white creatures you control get +1/+1.
// Other black creatures you control get +1/+1.
// Whenever you cast a white spell, you may tap target creature.
// Whenever you cast a black spell, you may destroy target creature if it's tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHBRINGER_LIEGE,
        "Deathbringer Liege",
        "{2}{W/B}{W/B}{W/B}",
        &["Horror"],
        3,
        4,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::White).other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Black).other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("Whenever you cast a white spell, you may tap target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Black)),
            vec![TargetSpec::creature()],
            // Whether it's tapped is checked as this resolves.
            Effect::Optional {
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().tapped(true),
                    },
                    Effect::Destroy(Objects::Target(0)),
                )),
            },
        )
        .with_text(
            "Whenever you cast a black spell, you may destroy target creature if it's tapped.",
        ),
    )
}
