use crate::helpers::*;
use crate::ids::HERITAGE_DRUID;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Heritage Druid: Tap three untapped Elves you control: Add {G}{G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERITAGE_DRUID,
        "Heritage Druid",
        "{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    // A mana ability with no {T} symbol: summoning-sick Elves may pay.
    .with_ability(mana_ability(
        vec![
            // Rule 109.2: any Elf permanent.
            Cost::tap_matching(
                ObjectFilter::permanent()
                    .subtype("Elf")
                    .you_control()
                    .tapped(false),
                3,
            ),
        ],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Green,
            ManaType::Green,
            ManaType::Green,
        ])),
    ))
}
