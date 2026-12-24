use crate::helpers::*;
use crate::ids::ARMISTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Armistice: {3}{W}{W}: You draw a card and target opponent gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARMISTICE, "Armistice", "{2}{W}").with_ability(
        Ability::activated(
            vec![mana("{3}{W}{W}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(3),
                },
            ]),
        )
        .with_text("{3}{W}{W}: You draw a card and target opponent gains 3 life."),
    )
}
