use crate::ids::GIFT_OF_STRANDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gift of Strands: Flash
// Enchant creature
// When this Aura enters, scry 2.
// Enchanted creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIFT_OF_STRANDS,
        "Gift of Strands",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When this Aura enters, scry 2."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
