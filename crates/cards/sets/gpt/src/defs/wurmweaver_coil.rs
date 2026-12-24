use crate::helpers::*;
use crate::ids::WURMWEAVER_COIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wurmweaver Coil: Enchant green creature
// Enchanted creature gets +6/+6.
// {G}{G}{G}, Sacrifice this Aura: Create a 6/6 green Wurm creature token.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WURMWEAVER_COIL,
        "Wurmweaver Coil",
        "{4}{G}{G}",
        ObjectFilter::creature().color(Color::Green),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 6, 6))
    .with_ability(
        Ability::activated(
            vec![mana("{G}{G}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::create_tokens(token("gpt", token_ids::WURM_6_6_GREEN), 1),
        )
        .with_text("{G}{G}{G}, Sacrifice this Aura: Create a 6/6 green Wurm creature token."),
    )
}
