use crate::helpers::*;
use crate::ids::SCION_OF_DRACO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;

// Scion of Draco: Domain — This spell costs {2} less to cast for each basic land type among lands you control.
// Flying
// Each creature you control has vigilance if it's white, hexproof if it's blue, lifelink if it's black, first strike if it's red, and trample if it's green.
pub fn card() -> CardDefinition {
    let if_color = |color, keyword| Ability::grant(creatures_you_control().color(color), keyword);
    CardDefinition::creature(SCION_OF_DRACO, "Scion of Draco", "{12}", &["Dragon"], 4, 4)
        .also_type(CardType::Artifact)
        // Rule 118.7a: reduces generic mana only.
        .with_ability(Ability::CostsLessBy(Amount::Scaled(Box::new(domain()), 2)))
        .with_keywords(&[Keyword::Flying])
        .with_ability(if_color(Color::White, Keyword::Vigilance))
        .with_ability(if_color(Color::Blue, Keyword::Hexproof))
        .with_ability(if_color(Color::Black, Keyword::Lifelink))
        .with_ability(if_color(Color::Red, Keyword::FirstStrike))
        .with_ability(if_color(Color::Green, Keyword::Trample))
}
