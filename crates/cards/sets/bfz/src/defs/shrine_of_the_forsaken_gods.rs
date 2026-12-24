use crate::helpers::*;
use crate::ids::SHRINE_OF_THE_FORSAKEN_GODS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Colorless};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Shrine of the Forsaken Gods: {T}: Add {C}.
// {T}: Add {C}{C}. Spend this mana only to cast colorless spells. Activate only if you control seven or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHRINE_OF_THE_FORSAKEN_GODS, "Shrine of the Forsaken Gods")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                n: 7,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![Colorless, Colorless]),
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().with(Predicate::ColorCount {
                            min: None,
                            max: Some(0),
                        })),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        }))
}
