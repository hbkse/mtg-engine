use crate::helpers::*;
use crate::ids::URZAS_WORKSHOP;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Urza's Workshop: {T}: Add {C}.
// Metalcraft — {T}: Add {C} for each Urza's land you control. Activate only if you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::land(URZAS_WORKSHOP, "Urza's Workshop")
        .with_subtypes(&["Urza's"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(metalcraft()),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Colorless,
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Urza's")
                        .you_control(),
                }),
            )
        }))
}
