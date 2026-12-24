use crate::helpers::*;
use crate::ids::CLAY_REVENANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Clay Revenant: This creature enters tapped.
// {2}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLAY_REVENANT, "Clay Revenant", "{1}", &["Golem"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::enters_tapped())
        .with_ability(graveyard_ability(
            vec![mana("{2}{B}")],
            Effect::ReturnToHand(Objects::This),
            None,
            "{2}{B}: Return this card from your graveyard to your hand.",
        ))
}
