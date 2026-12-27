use crate::helpers::*;
use crate::ids::GIVER_OF_RUNES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Giver of Runes: {T}: Another target creature you control gains protection from colorless or from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIVER_OF_RUNES,
        "Giver of Runes",
        "{W}",
        &["Kor", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::ChoiceOf(vec![
                // Rule 105.2c: colorless is a lack of color.
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).with(
                        Predicate::ColorCount {
                            min: None,
                            max: Some(0),
                        },
                    )),
                ).worded("Protection from colorless"),
                gains_protection_from_chosen_color(Objects::Target(0)).worded("Protection from the color of your choice"),
            ]),
        )
        .with_text("{T}: Another target creature you control gains protection from colorless or from the color of your choice until end of turn."),
    )
}
