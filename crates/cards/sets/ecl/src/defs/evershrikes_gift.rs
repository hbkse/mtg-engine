use crate::helpers::*;
use crate::ids::EVERSHRIKES_GIFT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Evershrike's Gift: Enchant creature
// Enchanted creature gets +1/+0 and has flying.
// {1}{W}, Blight 2: Return this card from your graveyard to your hand. Activate only as a sorcery. (To blight 2, put two -1/-1 counters on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EVERSHRIKES_GIFT,
        "Evershrike's Gift",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    // Rule 113.6: it works from the graveyard.
    .with_ability(
        from_graveyard(
            vec![mana("{1}{W}"), Cost::blight(2)],
            vec![],
            Effect::ReturnToHand(Objects::This),
            true,
        )
        .with_text("{1}{W}, Blight 2: Return this card from your graveyard to your hand. Activate only as a sorcery."),
    )
}
