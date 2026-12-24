use crate::helpers::*;
use crate::ids::CITADEL_OF_PAIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Citadel of Pain: At the beginning of each player's end step, this enchantment deals X damage to that player, where X is the number of untapped lands they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CITADEL_OF_PAIN, "Citadel of Pain", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            // Rule 608.2h: the lands are counted as it resolves.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .tapped(false)
                        .triggering_player_controls(),
                ),
            },
        )
        .with_text("At the beginning of each player's end step, this enchantment deals X damage to that player, where X is the number of untapped lands they control."),
    )
}
