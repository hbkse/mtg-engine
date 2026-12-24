use crate::helpers::*;
use crate::ids::DRAGON_SCALES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dragon Scales: Enchant creature
// Enchanted creature gets +1/+2 and has vigilance.
// When a creature with mana value 6 or greater enters, you may return this card from your graveyard to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRAGON_SCALES,
        "Dragon Scales",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(returns_attached_to_a_big_creature())
}
