use crate::helpers::*;
use crate::ids::WHIP_SILK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Whip Silk: Enchant creature
// Enchanted creature has reach.
// {G}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(WHIP_SILK, "Whip Silk", "{G}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        .with_ability(
            Ability::activated(
                vec![mana("{G}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{G}: Return this Aura to its owner's hand."),
        )
}
