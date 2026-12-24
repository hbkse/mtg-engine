use crate::ids::KOZILEKS_CHANNELER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Kozilek's Channeler: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOZILEKS_CHANNELER,
        "Kozilek's Channeler",
        "{5}",
        &["Eldrazi"],
        4,
        4,
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
    ))
}
