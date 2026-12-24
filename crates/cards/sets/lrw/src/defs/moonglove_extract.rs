use crate::ids::MOONGLOVE_EXTRACT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Moonglove Extract: Sacrifice this artifact: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOONGLOVE_EXTRACT, "Moonglove Extract", "{3}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Sacrifice this artifact: It deals 2 damage to any target."),
    )
}
