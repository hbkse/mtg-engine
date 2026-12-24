use crate::helpers::ice_age::{set_snow, snow, snow_land};
use crate::helpers::*;
use crate::ids::ARCUMS_WEATHERVANE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arcum's Weathervane: {2}, {T}: Target snow land is no longer snow.
// {2}, {T}: Target nonsnow basic land becomes snow.
pub fn card() -> CardDefinition {
    // Rule 611.2a: it lasts indefinitely.
    let becomes = |snow| Effect::Continuous {
        what: Objects::Target(0),
        kind: ContinuousEffectKind::Characteristics(set_snow(snow)),
        until_end_of_turn: false,
    };
    CardDefinition::artifact(ARCUMS_WEATHERVANE, "Arcum's Weathervane", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(snow_land())],
                becomes(false),
            )
            .with_text("{2}, {T}: Target snow land is no longer snow."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic)
                        .not_supertype(Supertype::Snow),
                )],
                becomes(true),
            )
            .with_text("{2}, {T}: Target nonsnow basic land becomes snow."),
        )
}
