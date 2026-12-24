use crate::helpers::*;
use crate::ids::KALEIDOSCORCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kaleidoscorch: Converge — Kaleidoscorch deals X damage to any target, where X is the number of colors of mana spent to cast this spell.
// Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KALEIDOSCORCH, "Kaleidoscorch", "{1}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: colors_spent(),
            },
        )
        .with_ability(Ability::flashback("{4}{R}"))
}
