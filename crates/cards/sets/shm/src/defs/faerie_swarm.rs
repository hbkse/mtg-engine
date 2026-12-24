use crate::helpers::*;
use crate::ids::FAERIE_SWARM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Faerie Swarm: Flying
// Faerie Swarm's power and toughness are each equal to the number of blue permanents you control.
pub fn card() -> CardDefinition {
    let blue = || count(ObjectFilter::permanent().color(Color::Blue).you_control());
    CardDefinition::creature(FAERIE_SWARM, "Faerie Swarm", "{3}{U}", &["Faerie"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Flying])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: blue(),
                toughness: blue(),
            },
        ))
}
