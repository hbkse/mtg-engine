use crate::helpers::*;
use crate::ids::GROUNDSKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Groundskeeper: {1}{G}: Return target basic land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROUNDSKEEPER,
        "Groundskeeper",
        "{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(Land)
                    .supertype(Supertype::Basic),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}{G}: Return target basic land card from your graveyard to your hand."),
    )
}
