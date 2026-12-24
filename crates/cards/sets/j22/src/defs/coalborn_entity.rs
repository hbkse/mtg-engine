use crate::helpers::*;
use crate::ids::COALBORN_ENTITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Coalborn Entity: {2}{R}: This creature deals 1 damage to target creature token, player, or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COALBORN_ENTITY, "Coalborn Entity", "{4}{R}", &["Elemental"], 4, 4)
        .with_ability(Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::creature().token(true)),
                TargetFilter::PlayerOrPlaneswalker,
            ]))],
            Effect::damage(1, 0),
        ).with_text("{2}{R}: This creature deals 1 damage to target creature token, player, or planeswalker."))
}
