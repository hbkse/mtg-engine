use crate::helpers::*;
use crate::ids::ALLY_ENCAMPMENT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ally Encampment: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast an Ally spell.
// {1}, {T}, Sacrifice this land: Return target Ally you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(ALLY_ENCAMPMENT, "Ally Encampment")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: all_colors(),
                        count: 1,
                    },
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().subtype("Ally")),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Ally").you_control(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}, {T}, Sacrifice this land: Return target Ally you control to its owner's hand."),
        )
}
