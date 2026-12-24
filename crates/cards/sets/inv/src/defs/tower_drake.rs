use crate::helpers::*;
use crate::ids::TOWER_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tower Drake: Flying
// {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOWER_DRAKE, "Tower Drake", "{2}{U}", &["Drake"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
                .with_text("{W}: This creature gets +0/+1 until end of turn."),
        )
}
