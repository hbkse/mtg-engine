use crate::helpers::*;
use crate::ids::HEARTWOOD_CRAFTER_SOUL_TETHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Heartwood Crafter: This creature enters prepared. {T}: Add {C}. This mana can't be spent to cast spells from your hand.
// // Soul Tether: Create a Heartwood token. (It's a red and green artifact with "{T}: Add {R} or {G}.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTWOOD_CRAFTER_SOUL_TETHER,
        "Heartwood Crafter",
        "{G}",
        &["Elf", "Artificer"],
        1,
        1,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(Ability::Activated(
        mtg_engine_core::ability::ActivatedAbility {
            mana_ability: true,
            ..mtg_engine_core::ability::ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                    // Rule 106.6: any spell cast from anywhere but a hand,
                    // any ability, or any other cost.
                    restriction: Some(ManaRestriction {
                        other_costs: true,
                        equip_abilities: false,
                        // Judged by the zone it's cast from (601.2a).
                        spells: Some(ObjectFilter::spell().not_cast_from_hand()),
                        abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        },
    ))
    .with_prepare_spell(soul_tether(HEARTWOOD_CRAFTER_SOUL_TETHER))
}
