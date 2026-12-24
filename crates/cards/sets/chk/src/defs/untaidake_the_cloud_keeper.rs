use crate::helpers::*;
use crate::ids::UNTAIDAKE_THE_CLOUD_KEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Untaidake, the Cloud Keeper: Untaidake enters tapped.
// {T}, Pay 2 life: Add {C}{C}. Spend this mana only to cast legendary spells.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNTAIDAKE_THE_CLOUD_KEEPER, "Untaidake, the Cloud Keeper")
        .legendary()
        .with_ability(Ability::enters_tapped())
        .with_ability(
            mana_ability(
                vec![Cost::Tap, Cost::PayLife(2)],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().supertype(Supertype::Legendary)),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
            .with_text(
                "{T}, Pay 2 life: Add {C}{C}. Spend this mana only to cast legendary spells.",
            ),
        )
}
