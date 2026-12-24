use crate::helpers::*;
use crate::ids::INFERNAL_TRIBUTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Infernal Tribute: {2}, Sacrifice a nontoken permanent: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INFERNAL_TRIBUTE, "Infernal Tribute", "{B}{B}{B}").with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().token(false).you_control()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice a nontoken permanent: Draw a card."),
    )
}
