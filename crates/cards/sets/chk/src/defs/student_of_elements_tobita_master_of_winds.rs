use crate::helpers::*;
use crate::ids::STUDENT_OF_ELEMENTS_TOBITA_MASTER_OF_WINDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Student of Elements: When this creature has flying, flip it.
// // Tobita, Master of Winds: Creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUDENT_OF_ELEMENTS_TOBITA_MASTER_OF_WINDS,
        "Student of Elements",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        // Rule 603.8: a state trigger.
        Ability::triggered(
            Trigger::State(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_keyword(Keyword::Flying),
            }),
            vec![],
            Effect::Flip(Objects::This),
        )
        .with_text("When this creature has flying, flip it."),
    )
    .flips_into(
        CardDefinition::creature(
            STUDENT_OF_ELEMENTS_TOBITA_MASTER_OF_WINDS,
            "Tobita, Master of Winds",
            "",
            &["Human", "Wizard"],
            3,
            3,
        )
        .legendary()
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Flying)),
    )
}
