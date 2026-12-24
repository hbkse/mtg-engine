use crate::helpers::*;
use crate::ids::LETHARGY_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lethargy Trap: If three or more creatures are attacking, you may pay {U} rather than pay this spell's mana cost.
// Attacking creatures get -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LETHARGY_TRAP, "Lethargy Trap", "{3}{U}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{U}"),
            condition: Some(Condition::AmountAtLeast {
                amount: count(ObjectFilter::creature().attacking()),
                n: 3,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                power: Amount::Fixed(-3),
                toughness: Amount::Fixed(0),
            },
        )
}
