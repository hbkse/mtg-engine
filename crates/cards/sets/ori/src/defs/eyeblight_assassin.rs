use crate::ids::EYEBLIGHT_ASSASSIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Eyeblight Assassin: When this creature enters, target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EYEBLIGHT_ASSASSIN,
        "Eyeblight Assassin",
        "{2}{B}",
        &["Elf", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::pump(0, -1, -1),
        )
        .with_text("When this creature enters, target creature an opponent controls gets -1/-1 until end of turn."),
    )
}
