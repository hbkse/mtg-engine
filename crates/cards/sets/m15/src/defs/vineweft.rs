use crate::helpers::*;
use crate::ids::VINEWEFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vineweft: Enchant creature
// Enchanted creature gets +1/+1.
// {4}{G}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(VINEWEFT, "Vineweft", "{G}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(graveyard_ability(
            vec![mana("{4}{G}")],
            Effect::ReturnToHand(Objects::This),
            None,
            "{4}{G}: Return this card from your graveyard to your hand.",
        ))
}
