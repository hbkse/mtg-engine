use crate::helpers::*;
use crate::ids::TOGETHER_AS_ONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Together as One: Converge — Target player draws X cards, Together as One deals X damage to any target, and you gain X life, where X is the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOGETHER_AS_ONE, "Together as One", "{6}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: colors_spent(),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: colors_spent(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: colors_spent(),
            },
        ]),
    )
}
