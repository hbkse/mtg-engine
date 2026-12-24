use crate::helpers::*;
use crate::ids::STAR_COMPASS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Star Compass: This artifact enters tapped.
// {T}: Add one mana of any color that a basic land you control could produce.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STAR_COMPASS, "Star Compass", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![Cost::Tap],
            // Rule 106.7: the colors those lands could produce now.
            Effect::produce(ManaProduce::could_produce(
                ObjectFilter::permanent()
                    .with_type(Land)
                    .supertype(Supertype::Basic)
                    .you_control(),
                true,
            )),
        ))
}
