use crate::helpers::*;
use crate::ids::LASHKNIFE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lashknife: If you control a Plains, you may tap an untapped creature you control rather than pay this spell's mana cost.
// Enchant creature
// Enchanted creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LASHKNIFE, "Lashknife", "{1}{W}", ObjectFilter::creature())
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(you_control_one(ObjectFilter::permanent().subtype("Plains"))),
            additional: vec![Cost::tap_matching(
                ObjectFilter::creature().you_control().tapped(false),
                1,
            )],
            spend_only_mana_from: None,
        })
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
}
