use crate::helpers::*;
use crate::ids::GLINTWING_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Glintwing Invoker: {7}{U}: This creature gets +3/+3 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLINTWING_INVOKER,
        "Glintwing Invoker",
        "{4}{U}",
        &["Human", "Wizard", "Mutant"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{7}{U}")],
            vec![],
            pump_and_grant(Objects::This, 3, 3, Keyword::Flying),
        )
        .with_text("{7}{U}: This creature gets +3/+3 and gains flying until end of turn."),
    )
}
