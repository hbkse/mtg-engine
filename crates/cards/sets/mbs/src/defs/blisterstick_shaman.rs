use crate::ids::BLISTERSTICK_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blisterstick Shaman: When this creature enters, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLISTERSTICK_SHAMAN,
        "Blisterstick Shaman",
        "{2}{R}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature enters, it deals 1 damage to any target."),
    )
}
