use crate::helpers::*;
use crate::ids::NEEDLEBITE_TRAP;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Needlebite Trap: If an opponent gained life this turn, you may pay {B} rather than pay this spell's mana cost.
// Target player loses 5 life and you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEEDLEBITE_TRAP, "Needlebite Trap", "{5}{B}{B}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{B}"),
            condition: Some(Condition::happened_this_turn(EventFilter::life_gained(
                Who::Opponent,
            ))),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(5, PlayerRef::Target(0)), Effect::gain_life(5)]),
        )
}
