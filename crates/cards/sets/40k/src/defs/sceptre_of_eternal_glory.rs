use crate::helpers::*;
use crate::ids::SCEPTRE_OF_ETERNAL_GLORY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sceptre of Eternal Glory: {T}: Add one mana of any color.
// {T}: Add three mana of any one color. Activate only if you control three or more lands with the same name.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCEPTRE_OF_ETERNAL_GLORY, "Sceptre of Eternal Glory", "{4}")
        .legendary()
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    what: Aggregate::GreatestNumberSharingAName,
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
