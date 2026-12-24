use crate::helpers::*;
use crate::ids::NECROPOLIS_FIEND;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Necropolis Fiend: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Flying
// {X}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROPOLIS_FIEND,
        "Necropolis Fiend",
        "{7}{B}{B}",
        &["Demon"],
        4,
        5,
    )
    .with_keywords(&[Delve, Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{X}"),
                Cost::Tap,
                Cost::ExileAnyNumber {
                    filter: ObjectFilter::card_in_graveyard().you_control(),
                    together: vec![Together::AtLeast(Amount::X), Together::AtMost(Amount::X)],
                },
            ],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::Scaled(Box::new(Amount::X), -1),
            },
        )
        .with_text("{X}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn."),
    )
}
