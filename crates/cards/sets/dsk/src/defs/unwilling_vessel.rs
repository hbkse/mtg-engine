use crate::helpers::*;
use crate::ids::UNWILLING_VESSEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Unwilling Vessel: Vigilance
// Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, put a possession counter on this creature.
// When this creature dies, create an X/X blue Spirit creature token with flying, where X is the number of counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNWILLING_VESSEL,
        "Unwilling Vessel",
        "{2}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: named("possession"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, put a possession counter on this creature."),
    )
    .with_ability(
        Ability::when_dies(Effect::sized_tokens(
            token("dsk", token_ids::SPIRIT_X_X_BLUE),
            Amount::Fixed(1),
            Amount::Quantity {
                of: Objects::This,
                what: Quantity::TotalCounters,
            },
        ))
        .with_text("When this creature dies, create an X/X blue Spirit creature token with flying, where X is the number of counters on this creature."),
    )
}
