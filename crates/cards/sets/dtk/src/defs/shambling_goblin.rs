use crate::helpers::*;
use crate::ids::SHAMBLING_GOBLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shambling Goblin: When this creature dies, target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAMBLING_GOBLIN, "Shambling Goblin", "{B}", &["Zombie", "Goblin"], 1, 1)
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -1, -1),
        )
        .with_text("When this creature dies, target creature an opponent controls gets -1/-1 until end of turn."),
    )
}
