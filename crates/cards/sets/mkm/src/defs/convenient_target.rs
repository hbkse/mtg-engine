use crate::helpers::*;
use crate::ids::CONVENIENT_TARGET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Convenient Target: Enchant creature
// When this Aura enters, suspect enchanted creature. (It has menace and can't block.)
// Enchanted creature gets +1/+1.
// {2}{R}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONVENIENT_TARGET,
        "Convenient Target",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::suspect(Objects::Attached)).with_text(
            "When this Aura enters, suspect enchanted creature. (It has menace and can't block.)",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(graveyard_ability(
        vec![mana("{2}{R}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{R}: Return this card from your graveyard to your hand.",
    ))
}
