use crate::ids::TRAGIC_BANSHEE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Tragic Banshee: Morbid — When this creature enters, target creature an opponent controls gets -1/-1 until end of turn. If a creature died this turn, that creature gets -13/-13 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAGIC_BANSHEE,
        "Tragic Banshee",
        "{4}{B}",
        &["Spirit"],
        5,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature().opponent_controls()],
        Effect::if_else(
            Condition::creature_died_this_turn(),
            Effect::pump(0, -13, -13),
            Effect::pump(0, -1, -1),
        ),
    ).with_text("Morbid — When this creature enters, target creature an opponent controls gets -1/-1 until end of turn. If a creature died this turn, that creature gets -13/-13 until end of turn instead."))
}
