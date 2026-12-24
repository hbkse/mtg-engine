use crate::ids::SEISMIC_ASSAULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seismic Assault: Discard a land card: This enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEISMIC_ASSAULT, "Seismic Assault", "{R}{R}{R}").with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Land),
            )],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Discard a land card: This enchantment deals 2 damage to any target."),
    )
}
