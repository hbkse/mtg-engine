use crate::helpers::*;
use crate::ids::INTREPID_STABLEMASTER;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Green};
use mtg_engine_core::target::ObjectFilter;

// Intrepid Stablemaster: Reach
// {T}: Add {G}.
// {T}: Add two mana of any one color. Spend this mana only to cast Mount or Vehicle spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_STABLEMASTER,
        "Intrepid Stablemaster",
        "{1}{G}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::tap_for_mana(Green))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 2,
        },
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().subtype("Mount").subtype("Vehicle")),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
