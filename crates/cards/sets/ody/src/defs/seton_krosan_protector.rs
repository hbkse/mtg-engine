use crate::helpers::*;
use crate::ids::SETON_KROSAN_PROTECTOR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Seton, Krosan Protector: Tap an untapped Druid you control: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETON_KROSAN_PROTECTOR,
        "Seton, Krosan Protector",
        "{G}{G}{G}",
        &["Centaur", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(mana_ability(
        vec![Cost::tap_matching(
            ObjectFilter::permanent().subtype("Druid").you_control(),
            1,
        )],
        Effect::add_mana(ManaType::Green),
    ))
}
