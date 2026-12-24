use crate::helpers::*;
use crate::ids::DRACONIC_LORE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Draconic Lore: This spell costs {2} less to cast if you control a Dragon.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRACONIC_LORE, "Draconic Lore", "{5}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(you_control_one(ObjectFilter::permanent().subtype("Dragon"))),
        })
        .spell(vec![], Effect::draw(3))
}
