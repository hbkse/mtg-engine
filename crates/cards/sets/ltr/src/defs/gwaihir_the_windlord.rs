use crate::helpers::*;
use crate::ids::GWAIHIR_THE_WINDLORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gwaihir the Windlord: This spell costs {2} less to cast as long as you've drawn two or more cards this turn.
// Flying, vigilance
// Other Birds you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GWAIHIR_THE_WINDLORD,
        "Gwaihir the Windlord",
        "{4}{W}{U}",
        &["Bird", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(drawn_two_this_turn()),
    })
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Bird")
            .you_control()
            .other(),
        Keyword::Vigilance,
    ))
}
