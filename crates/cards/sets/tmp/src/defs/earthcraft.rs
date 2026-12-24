use crate::helpers::*;
use crate::ids::EARTHCRAFT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Earthcraft: Tap an untapped creature you control: Untap target basic land.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EARTHCRAFT, "Earthcraft", "{1}{G}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control(), 1)],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Tap an untapped creature you control: Untap target basic land."),
    )
}
