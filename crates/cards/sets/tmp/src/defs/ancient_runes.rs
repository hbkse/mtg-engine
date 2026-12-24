use crate::helpers::*;
use crate::ids::ANCIENT_RUNES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ancient Runes: At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of artifacts they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANCIENT_RUNES, "Ancient Runes", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .triggering_player_controls(),
                ),
            },
        )
        .with_text("At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of artifacts they control."),
    )
}
