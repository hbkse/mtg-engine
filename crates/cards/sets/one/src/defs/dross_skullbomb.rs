use crate::helpers::*;
use crate::ids::DROSS_SKULLBOMB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dross Skullbomb: {1}, Sacrifice this artifact: Draw a card.
// {2}{B}, Sacrifice this artifact: Return target creature card from your graveyard to your hand. Draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    skullbomb(
        DROSS_SKULLBOMB,
        "Dross Skullbomb",
        "{2}{B}",
        "Return target creature card from your graveyard to your hand.",
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(mtg_engine_core::card::CardType::Creature)
                .you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
