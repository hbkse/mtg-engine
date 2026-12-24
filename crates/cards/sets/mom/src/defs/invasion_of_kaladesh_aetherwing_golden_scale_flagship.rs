use crate::helpers::*;
use crate::ids::INVASION_OF_KALADESH_AETHERWING_GOLDEN_SCALE_FLAGSHIP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Invasion of Kaladesh: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, create a 1/1 colorless Thopter artifact creature token with flying.
// // Aetherwing, Golden-Scale Flagship: Flying
// Aetherwing's power is equal to the number of artifacts you control.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_KALADESH_AETHERWING_GOLDEN_SCALE_FLAGSHIP,
        "Invasion of Kaladesh",
        "{U}{R}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("mom", token_ids::THOPTER_1_1_COLORLESS), 1))
            .with_text("When this Siege enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
    .with_back_face(
        CardDefinition::artifact(
            INVASION_OF_KALADESH_AETHERWING_GOLDEN_SCALE_FLAGSHIP,
            "Aetherwing, Golden-Scale Flagship",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_color_indicator(&[Color::Blue, Color::Red])
        .with_pt(0, 4)
        .star_pt(true, false)
        .with_keywords(&[Flying])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
            toughness: Amount::Fixed(4),
        }))
        .with_ability(Ability::crew(1)),
    )
}
