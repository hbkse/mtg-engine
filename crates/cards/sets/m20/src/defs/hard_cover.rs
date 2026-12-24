use crate::helpers::*;
use crate::ids::HARD_COVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hard Cover: Enchant creature
// Enchanted creature gets +0/+2 and has "{T}: Draw a card, then discard a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(HARD_COVER, "Hard Cover", "{U}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(vec![Cost::Tap], vec![], loot())
                    .with_text("{T}: Draw a card, then discard a card."),
            ),
        }))
}
