use crate::helpers::*;
use crate::ids::YAVIMAYA_KAVU;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Yavimaya Kavu: Yavimaya Kavu's power is equal to the number of red creatures on the battlefield.
// Yavimaya Kavu's toughness is equal to the number of green creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YAVIMAYA_KAVU, "Yavimaya Kavu", "{2}{R}{G}", &["Kavu"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: characteristic-defining abilities.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(ObjectFilter::creature().color(Color::Red)),
                toughness: count(ObjectFilter::creature().color(Color::Green)),
            },
        ))
}
