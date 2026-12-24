use crate::helpers::*;
use crate::ids::SHATTER_THE_OATH;
use crate::token_ids::WICKED;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shatter the Oath: Destroy target creature or enchantment. Create a Wicked Role token attached to up to one target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1 life.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHATTER_THE_OATH, "Shatter the Oath", "{3}{B}{B}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Enchantment]),
            ),
            TargetSpec::object(ObjectFilter::creature().you_control())
                .optional()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            create_role(WICKED, Objects::Target(1)),
        ]),
    )
}
