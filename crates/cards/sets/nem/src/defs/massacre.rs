use crate::helpers::*;
use crate::ids::MASSACRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Massacre: If an opponent controls a Plains and you control a Swamp, you may cast this spell without paying its mana cost.
// All creatures get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASSACRE, "Massacre", "{2}{B}{B}")
        // Rule 118.9: an alternative cost of nothing.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::All(vec![
                one_exists(
                    ObjectFilter::permanent()
                        .subtype("Plains")
                        .opponent_controls(),
                ),
                you_control_one(ObjectFilter::permanent().subtype("Swamp")),
            ])),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        )
}
