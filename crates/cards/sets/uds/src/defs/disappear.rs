use crate::helpers::*;
use crate::ids::DISAPPEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Disappear: Enchant creature
// {U}: Return enchanted creature and this Aura to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DISAPPEAR,
        "Disappear",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().this(),
                ObjectFilter::attached(),
            ]))),
        )
        .with_text("{U}: Return enchanted creature and this Aura to their owners' hands."),
    )
}
