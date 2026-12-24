use crate::helpers::*;
use crate::ids::PYRAMID_OF_THE_PANTHEON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pyramid of the Pantheon: {2}, {T}: Add one mana of any color. Put a brick counter on this artifact.
// {T}: Add three mana of any one color. Activate only if there are three or more brick counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PYRAMID_OF_THE_PANTHEON, "Pyramid of the Pantheon", "{1}")
        .with_ability(Ability::mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                put_counters(Objects::This, named("brick"), 1),
            ]),
        ))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("brick")),
                },
                n: 3,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 3,
                }),
            )
        }))
}
