use crate::helpers::*;
use crate::ids::FORATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Foratog: {G}, Sacrifice a Forest: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FORATOG, "Foratog", "{2}{G}", &["Atog"], 1, 2).with_ability(
        Ability::activated(
            vec![
                mana("{G}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Forest")),
            ],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{G}, Sacrifice a Forest: This creature gets +2/+2 until end of turn."),
    )
}
