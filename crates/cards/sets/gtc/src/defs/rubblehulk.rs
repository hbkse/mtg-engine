use crate::helpers::*;
use crate::ids::RUBBLEHULK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rubblehulk: Rubblehulk's power and toughness are each equal to the number of lands you control.
// Bloodrush — {1}{R}{G}, Discard this card: Target attacking creature gets +X/+X until end of turn, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(RUBBLEHULK, "Rubblehulk", "{4}{R}{G}", &["Elemental"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: lands(),
                toughness: lands(),
            },
        ))
        .with_ability(bloodrush(
            "{1}{R}{G}",
            Effect::Pump {
                what: Objects::Target(0),
                power: lands(),
                toughness: lands(),
            },
            "Bloodrush — {1}{R}{G}, Discard this card: Target attacking creature gets +X/+X until end of turn, where X is the number of lands you control.",
        ))
}
