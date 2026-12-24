use crate::helpers::*;
use crate::ids::CORRUPTED_CROSSROADS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Corrupted Crossroads: {T}: Add {C}. ({C} represents colorless mana.)
// {T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast a spell with devoid.
pub fn card() -> CardDefinition {
    CardDefinition::land(CORRUPTED_CROSSROADS, "Corrupted Crossroads")
        .with_ability(Ability::tap_for_mana(Colorless))
        // Rule 106.6: spent only on a spell with devoid (702.114).
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: ANY_COLOR.to_vec(),
                        count: 1,
                    },
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().with_keyword(Keyword::Devoid)),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        }))
}
