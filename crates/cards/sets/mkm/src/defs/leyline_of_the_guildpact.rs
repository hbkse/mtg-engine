use crate::helpers::*;
use crate::ids::LEYLINE_OF_THE_GUILDPACT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Leyline of the Guildpact: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Each nonland permanent you control is all colors.
// Lands you control are every basic land type in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        LEYLINE_OF_THE_GUILDPACT,
        "Leyline of the Guildpact",
        "{G/W}{G/U}{B/G}{R/G}",
    )
    .with_ability(Ability::Static(
        StaticAbility::may_begin_game_on_battlefield(),
    ))
    // Rule 105.3: all five colors.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: nonland_permanent().you_control(),
        changes: CharacteristicChanges {
            set_colors: Some(vec![
                Color::White,
                Color::Blue,
                Color::Black,
                Color::Red,
                Color::Green,
            ]),
            ..Default::default()
        },
    }))
    // Rule 305.7: a land with a basic land type has its mana ability.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        changes: CharacteristicChanges {
            add_subtypes: ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            ..Default::default()
        },
    }))
}
