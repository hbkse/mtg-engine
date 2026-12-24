use crate::helpers::*;
use crate::ids::SKYBLADES_BOON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skyblade's Boon: Enchant creature
// Enchanted creature gets +1/+1 and has flying.
// {2}{W}: Return Skyblade's Boon to its owner's hand. Activate only if Skyblade's Boon is on the battlefield or in your graveyard.
pub fn card() -> CardDefinition {
    let text = "{2}{W}: Return Skyblade's Boon to its owner's hand. Activate only if Skyblade's Boon is on the battlefield or in your graveyard.";
    CardDefinition::aura(
        SKYBLADES_BOON,
        "Skyblade's Boon",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    // Rule 113.6b: the ability works in both zones, one half in each.
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text(text),
    )
    .with_ability(
        from_graveyard(
            vec![mana("{2}{W}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
            false,
        )
        .with_text(text),
    )
}
