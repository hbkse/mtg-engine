use crate::helpers::*;
use crate::ids::LEAFKIN_DRUID;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;

// Leafkin Druid: {T}: Add {G}. If you control four or more creatures, add {G}{G} instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAFKIN_DRUID,
        "Leafkin Druid",
        "{1}{G}",
        &["Elemental", "Druid"],
        0,
        3,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::if_else(
            control_at_least(ObjectFilter::creature(), 4),
            Effect::produce(ManaProduce::Fixed(vec![Green, Green])),
            Effect::produce(ManaProduce::Fixed(vec![Green])),
        ),
    ))
}
