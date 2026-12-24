use crate::helpers::*;
use crate::ids::INVASION_OF_XEREX_VERTEX_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Invasion of Xerex: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, return up to one target creature to its owner's hand.
// // Vertex Paladin: Flying
// Vertex Paladin's power and toughness are each equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    let creatures = || count(creatures_you_control());
    CardDefinition::battle(
        INVASION_OF_XEREX_VERTEX_PALADIN,
        "Invasion of Xerex",
        "{2}{W}{U}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this Siege enters, return up to one target creature to its owner's hand."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_XEREX_VERTEX_PALADIN,
            "Vertex Paladin",
            "",
            &["Angel", "Knight"],
            0,
            0,
        )
        .with_color_indicator(&[Color::White, Color::Blue])
        .star_pt(true, true)
        .with_keywords(&[Flying])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: creatures(),
                toughness: creatures(),
            },
        )),
    )
}
