use crate::helpers::*;
use crate::ids::MOLTEN_VORTEX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Molten Vortex: {R}, Discard a land card: This enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOLTEN_VORTEX, "Molten Vortex", "{R}").with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Land)),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, Discard a land card: This enchantment deals 2 damage to any target."),
    )
}
