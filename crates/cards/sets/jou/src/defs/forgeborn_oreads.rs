use crate::helpers::*;
use crate::ids::FORGEBORN_OREADS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Forgeborn Oreads: Constellation — Whenever this creature or another enchantment you control enters, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORGEBORN_OREADS,
        "Forgeborn Oreads",
        "{2}{R}{R}",
        &["Nymph"],
        4,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, this creature deals 1 damage to any target."),
    )
}
