use crate::helpers::*;
use crate::ids::PHYREXIAN_INFILTRATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Infiltrator: {2}{U}{U}: Exchange control of this creature and target creature. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHYREXIAN_INFILTRATOR, "Phyrexian Infiltrator", "{2}{B}", &["Phyrexian", "Minion"], 2, 2)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}")],
            vec![TargetSpec::creature()],
            Effect::ExchangeControl {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("{2}{U}{U}: Exchange control of this creature and target creature. (This effect lasts indefinitely.)"),
    )
}
