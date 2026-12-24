use crate::helpers::ice_age::upkeep_or_sacrifice;
use crate::ids::DROUGHT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Drought: At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.
// Spells cost an additional "Sacrifice a Swamp" to cast for each black mana symbol in their mana costs.
// Activated abilities cost an additional "Sacrifice a Swamp" to activate for each black mana symbol in their activation costs.
pub fn card() -> CardDefinition {
    let swamp =
        || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Swamp").you_control());
    let anything = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::enchantment(DROUGHT, "Drought", "{2}{W}{W}")
        .with_ability(upkeep_or_sacrifice("{W}{W}").with_text(
            "At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.",
        ))
        .with_ability(
            // Rules 107.4 / 601.2f: whoever casts or activates sacrifices the Swamps.
            Ability::Static(StaticAbility::SpellCostsAlso {
                spells: anything(),
                costs: vec![swamp()],
                per_symbol: Some(Color::Black),
            }),
        )
        .with_ability(Ability::Static(
            StaticAbility::activation_cost_increase(anything(), "{0}")
                .plus_costs(vec![swamp()])
                .for_each_symbol(Color::Black),
        ))
}
