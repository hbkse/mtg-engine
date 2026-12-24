use crate::helpers::*;
use crate::ids::BASALT_GARGOYLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Basalt Gargoyle: Flying
// Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// {R}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASALT_GARGOYLE,
        "Basalt Gargoyle",
        "{2}{R}",
        &["Gargoyle"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::echo("{2}{R}"))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{R}"))],
            vec![],
            Effect::pump_self(0, 1),
        )
        .with_text("{R}: This creature gets +0/+1 until end of turn."),
    )
}
