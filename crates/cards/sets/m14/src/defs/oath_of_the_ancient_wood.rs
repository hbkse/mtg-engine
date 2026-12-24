use crate::helpers::*;
use crate::ids::OATH_OF_THE_ANCIENT_WOOD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oath of the Ancient Wood: Whenever this enchantment or another enchantment you control enters, you may put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        OATH_OF_THE_ANCIENT_WOOD,
        "Oath of the Ancient Wood",
        "{2}{G}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            ),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(plus_one_counter(Objects::Target(0))),
            },
        )
        .with_text("Whenever this enchantment or another enchantment you control enters, you may put a +1/+1 counter on target creature."),
    )
}
