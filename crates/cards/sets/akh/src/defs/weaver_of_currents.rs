use crate::helpers::*;
use crate::ids::WEAVER_OF_CURRENTS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Weaver of Currents: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEAVER_OF_CURRENTS,
        "Weaver of Currents",
        "{1}{G}{U}",
        &["Snake", "Druid"],
        2,
        2,
    )
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
        ManaType::Colorless,
        ManaType::Colorless,
    ]))))
}
