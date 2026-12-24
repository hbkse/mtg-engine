use crate::ids::PUTREFAX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Putrefax: Trample, haste
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUTREFAX,
        "Putrefax",
        "{3}{G}{G}",
        &["Phyrexian", "Horror"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste, Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
