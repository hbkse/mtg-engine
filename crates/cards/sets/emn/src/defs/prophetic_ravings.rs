use crate::ids::PROPHETIC_RAVINGS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Prophetic Ravings: Enchant creature
// Enchanted creature has haste and "{T}, Discard a card: Draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PROPHETIC_RAVINGS,
        "Prophetic Ravings",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
                .with_text("{T}, Discard a card: Draw a card."),
        ),
    }))
}
