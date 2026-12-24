use crate::helpers::*;
use crate::ids::DRAGON_SHADOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dragon Shadow: Enchant creature
// Enchanted creature gets +1/+0 and has fear. (It can't be blocked except by artifact creatures and/or black creatures.)
// When a creature with mana value 6 or greater enters, you may return this card from your graveyard to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRAGON_SHADOW,
        "Dragon Shadow",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Fear))
    .with_ability(returns_attached_to_a_big_creature())
}
