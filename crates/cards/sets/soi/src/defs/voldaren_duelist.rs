use crate::ids::VOLDAREN_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Voldaren Duelist: Haste
// When this creature enters, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLDAREN_DUELIST,
        "Voldaren Duelist",
        "{3}{R}",
        &["Vampire", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this creature enters, target creature can't block this turn."),
    )
}
