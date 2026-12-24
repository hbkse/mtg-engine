use crate::helpers::*;
use crate::ids::GLADIOLUS_AMICITIA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gladiolus Amicitia: When Gladiolus Amicitia enters, search your library for a land card, put it onto the battlefield tapped, then shuffle.
// Landfall — Whenever a land you control enters, another target creature you control gets +2/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLADIOLUS_AMICITIA,
        "Gladiolus Amicitia",
        "{4}{R}{G}",
        &["Human", "Warrior"],
        6,
        6,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Land), 1, CardDestination::BattlefieldTapped))
        .with_text("When Gladiolus Amicitia enters, search your library for a land card, put it onto the battlefield tapped, then shuffle."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(creatures_you_control().other())],
            pump_and_grant(0, 2, 2, Keyword::Trample),
        )
        .with_text("Landfall — Whenever a land you control enters, another target creature you control gets +2/+2 and gains trample until end of turn."),
    )
}
