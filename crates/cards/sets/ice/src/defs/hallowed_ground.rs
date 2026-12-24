use crate::helpers::*;
use crate::ids::HALLOWED_GROUND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hallowed Ground: {W}{W}: Return target nonsnow land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HALLOWED_GROUND, "Hallowed Ground", "{1}{W}").with_ability(
        Ability::activated(
            vec![mana("{W}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Snow)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{W}{W}: Return target nonsnow land you control to its owner's hand."),
    )
}
