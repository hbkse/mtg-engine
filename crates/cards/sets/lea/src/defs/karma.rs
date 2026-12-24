use crate::helpers::*;
use crate::ids::KARMA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Karma: At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of Swamps they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KARMA, "Karma", "{2}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: count(
                    ObjectFilter::permanent()
                        .subtype("Swamp")
                        .triggering_player_controls(),
                ),
            },
        )
        .with_text("At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of Swamps they control."),
    )
}
