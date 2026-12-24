use crate::helpers::*;
use crate::ids::JEWELED_LOTUS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jeweled Lotus: {T}, Sacrifice this artifact: Add three mana of any one color. Spend this mana only to cast your commander.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JEWELED_LOTUS, "Jeweled Lotus", "{0}").with_ability(
        mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 3,
                },
                // Rule 903.3: with no commander, on nothing.
                restriction: Some(ManaRestriction {
                    spells: Some(
                        ObjectFilter::spell()
                            .commander()
                            .owned_by(ControllerFilter::You),
                    ),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
        .with_text("{T}, Sacrifice this artifact: Add three mana of any one color. Spend this mana only to cast your commander."),
    )
}
