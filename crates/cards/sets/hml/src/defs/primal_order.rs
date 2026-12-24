use crate::helpers::*;
use crate::ids::PRIMAL_ORDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Primal Order: At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of nonbasic lands they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMAL_ORDER, "Primal Order", "{2}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic)
                        .triggering_player_controls(),
                ),
            },
        )
        .with_text("At the beginning of each player's upkeep, this enchantment deals damage to that player equal to the number of nonbasic lands they control."),
    )
}
