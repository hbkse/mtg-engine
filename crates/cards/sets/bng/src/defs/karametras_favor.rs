use crate::helpers::*;
use crate::ids::KARAMETRAS_FAVOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Karametra's Favor: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature has "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KARAMETRAS_FAVOR,
        "Karametra's Favor",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
}
