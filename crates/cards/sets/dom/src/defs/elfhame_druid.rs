use crate::ids::ELFHAME_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Elfhame Druid: {T}: Add {G}.
// {T}: Add {G}{G}. Spend this mana only to cast kicked spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELFHAME_DRUID,
        "Elfhame Druid",
        "{1}{G}",
        &["Elf", "Druid"],
        0,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().kicked()),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
