use crate::helpers::*;
use crate::ids::INFERNO_TRAP;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Inferno Trap: If you've been dealt damage by two or more creatures this turn, you may pay {R} rather than pay this spell's mana cost.
// Inferno Trap deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFERNO_TRAP, "Inferno Trap", "{3}{R}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{R}"),
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::CountDistinct {
                    event: EventFilter::player_dealt_damage(Who::You, None)
                        .source(ObjectFilter::creature()),
                    window: Window::ThisTurn,
                    role: EventRole::Source,
                },
                n: 2,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
