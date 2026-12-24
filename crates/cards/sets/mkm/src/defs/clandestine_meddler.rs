use crate::helpers::creatures_you_control;
use crate::ids::CLANDESTINE_MEDDLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::TargetSpec;

// Clandestine Meddler: When this creature enters, suspect up to one other target creature you control. (A suspected creature has menace and can't block.)
// Whenever one or more suspected creatures you control attack, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLANDESTINE_MEDDLER,
        "Clandestine Meddler",
        "{2}{B}",
        &["Vampire", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other()).optional()],
            Effect::suspect(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, suspect up to one other target creature you control.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(creatures_you_control().suspected(true)),
            ),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever one or more suspected creatures you control attack, surveil 1."),
    )
}
