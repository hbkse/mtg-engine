use crate::helpers::*;
use crate::ids::ARYEL_KNIGHT_OF_WINDGRACE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aryel, Knight of Windgrace: Vigilance
// {2}{W}, {T}: Create a 2/2 white Knight creature token with vigilance.
// {B}, {T}, Tap X untapped Knights you control: Destroy target creature with power X or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARYEL_KNIGHT_OF_WINDGRACE,
        "Aryel, Knight of Windgrace",
        "{2}{W}{B}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("dom", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
        )
        .with_text("{2}{W}, {T}: Create a 2/2 white Knight creature token with vigilance."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::Tap,
                Cost::TapXMatching(
                    ObjectFilter::creature()
                        .subtype("Knight")
                        .you_control()
                        .tapped(false),
                ),
            ],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::X),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}, {T}, Tap X untapped Knights you control: Destroy target creature with power X or less."),
    )
}
