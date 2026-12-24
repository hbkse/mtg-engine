use crate::helpers::*;
use crate::ids::DRAGON_FANGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dragon Fangs: Enchant creature
// Enchanted creature gets +1/+1 and has trample.
// When a creature with mana value 6 or greater enters, you may return this card from your graveyard to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRAGON_FANGS,
        "Dragon Fangs",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(returns_attached_to_a_big_creature())
}
