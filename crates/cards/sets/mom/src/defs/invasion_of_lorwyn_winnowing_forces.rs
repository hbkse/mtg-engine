use crate::helpers::*;
use crate::ids::INVASION_OF_LORWYN_WINNOWING_FORCES;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Lorwyn: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, destroy target non-Elf creature an opponent controls with power X or less, where X is the number of lands you control.
// // Winnowing Forces: Winnowing Forces's power and toughness are each equal to the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::battle(
        INVASION_OF_LORWYN_WINNOWING_FORCES,
        "Invasion of Lorwyn",
        "{4}{B}{G}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_subtype("Elf")
                    .opponent_controls()
                    .max_power_amount(lands()),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this Siege enters, destroy target non-Elf creature an opponent controls with power X or less, where X is the number of lands you control."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_LORWYN_WINNOWING_FORCES,
            "Winnowing Forces",
            "",
            &["Elf", "Warrior"],
            0,
            0,
        )
        .with_color_indicator(&[Color::Black, Color::Green])
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        })),
    )
}
