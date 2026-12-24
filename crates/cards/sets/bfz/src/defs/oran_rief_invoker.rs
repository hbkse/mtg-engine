use crate::helpers::*;
use crate::ids::ORAN_RIEF_INVOKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Oran-Rief Invoker: {8}: This creature gets +5/+5 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORAN_RIEF_INVOKER,
        "Oran-Rief Invoker",
        "{1}{G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(5, 5),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("{8}: This creature gets +5/+5 and gains trample until end of turn."),
    )
}
