use crate::helpers::*;
use crate::ids::ARGIVIAN_ARCHAEOLOGIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Argivian Archaeologist: {W}{W}, {T}: Return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGIVIAN_ARCHAEOLOGIST,
        "Argivian Archaeologist",
        "{1}{W}{W}",
        &["Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{W}{W}, {T}: Return target artifact card from your graveyard to your hand."),
    )
}
