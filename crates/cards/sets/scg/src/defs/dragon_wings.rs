use crate::helpers::*;
use crate::ids::DRAGON_WINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dragon Wings: Enchant creature
// Enchanted creature has flying.
// Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// When a creature with mana value 6 or greater enters, you may return this card from your graveyard to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRAGON_WINGS,
        "Dragon Wings",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::cycling("{1}{U}"))
    .with_ability(returns_attached_to_a_big_creature())
}
