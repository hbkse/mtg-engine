use crate::helpers::*;
use crate::ids::ROFELLOS_LLANOWAR_EMISSARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Rofellos, Llanowar Emissary: {T}: Add {G} for each Forest you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROFELLOS_LLANOWAR_EMISSARY,
        "Rofellos, Llanowar Emissary",
        "{G}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Green,
            filter: ObjectFilter::permanent().subtype("Forest").you_control(),
        }),
    ))
}
