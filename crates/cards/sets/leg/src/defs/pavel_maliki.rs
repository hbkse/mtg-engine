use crate::helpers::*;
use crate::ids::PAVEL_MALIKI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pavel Maliki: {B}{R}: Pavel Maliki gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAVEL_MALIKI, "Pavel Maliki", "{4}{B}{R}", &["Human"], 5, 3)
        .legendary()
        .with_ability(
            Ability::activated(vec![mana("{B}{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{B}{R}: Pavel Maliki gets +1/+0 until end of turn."),
        )
}
