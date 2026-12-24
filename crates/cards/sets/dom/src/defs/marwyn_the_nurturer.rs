use crate::helpers::*;
use crate::ids::MARWYN_THE_NURTURER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Marwyn, the Nurturer: Whenever another Elf you control enters, put a +1/+1 counter on Marwyn.
// {T}: Add an amount of {G} equal to Marwyn's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARWYN_THE_NURTURER,
        "Marwyn, the Nurturer",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Elf")
                    .you_control()
                    .other(),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another Elf you control enters, put a +1/+1 counter on Marwyn."),
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Green],
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        }),
    ))
}
