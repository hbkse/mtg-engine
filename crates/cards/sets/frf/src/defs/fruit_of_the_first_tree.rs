use crate::ids::FRUIT_OF_THE_FIRST_TREE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fruit of the First Tree: Enchant creature
// When enchanted creature dies, you gain X life and draw X cards, where X is its toughness.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::Toughness,
    };
    CardDefinition::aura(FRUIT_OF_THE_FIRST_TREE, "Fruit of the First Tree", "{3}{G}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                // Its toughness as it last existed.
                Effect::seq(vec![
                    Effect::GainLife { player: PlayerRef::Controller, amount: x() },
                    Effect::DrawCards { player: PlayerRef::Controller, count: x() },
                ]),
            )
            .with_text("When enchanted creature dies, you gain X life and draw X cards, where X is its toughness."),
        )
}
