use crate::ids::DAYBREAK_COMBATANTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Daybreak Combatants: Haste
// When this creature enters, target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAYBREAK_COMBATANTS,
        "Daybreak Combatants",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("When this creature enters, target creature gets +2/+0 until end of turn."),
    )
}
