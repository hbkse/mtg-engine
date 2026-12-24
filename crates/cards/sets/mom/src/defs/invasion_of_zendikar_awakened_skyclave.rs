use crate::helpers::*;
use crate::ids::INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Vigilance},
    StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CharacteristicChanges};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Invasion of Zendikar: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
// // Awakened Skyclave: Vigilance, haste
// As long as this creature is on the battlefield, it's a land in addition to its other types.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE,
        "Invasion of Zendikar",
        "{3}{G}",
        &["Siege"],
        3,
    )
    .with_ability(
        Ability::when_enters(search_basic_lands(2, CardDestination::BattlefieldTapped))
            .with_text("When this Siege enters, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE,
            "Awakened Skyclave",
            "",
            &["Elemental"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Vigilance, Haste])
        // Rule 205.1b: a land in addition to its other types.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Land],
                ..Default::default()
            },
        }))
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors())),
    )
}
