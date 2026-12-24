use crate::helpers::*;
use crate::ids::TARANIKA_AKROAN_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Taranika, Akroan Veteran: Vigilance
// Whenever Taranika attacks, untap another target creature you control. Until end of turn, that creature has base power and toughness 4/4 and gains indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TARANIKA_AKROAN_VETERAN,
        "Taranika, Akroan Veteran",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    Amount::Fixed(4),
                    Amount::Fixed(4),
                    true,
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        )
        .with_text("Whenever Taranika attacks, untap another target creature you control. Until end of turn, that creature has base power and toughness 4/4 and gains indestructible."),
    )
}
