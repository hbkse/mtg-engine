use crate::helpers::*;
use crate::ids::WHIPLASH_TRAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Whiplash Trap: If an opponent had two or more creatures enter the battlefield under their control this turn, you may pay {U} rather than pay this spell's mana cost.
// Return two target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHIPLASH_TRAP, "Whiplash Trap", "{3}{U}{U}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{U}"),
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::count_this_turn(EventFilter::enters(
                    ObjectFilter::creature().opponent_controls(),
                )),
                n: 2,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
