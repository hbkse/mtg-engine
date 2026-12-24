use crate::helpers::*;
use crate::ids::ABYSSAL_LOTUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::target::FilterZone;

// Abyssal Lotus: This artifact enters tapped.
// Descend 8 — {T}, Exile this artifact: Add three mana of any one color. Activate only if there are eight or more permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ABYSSAL_LOTUS, "Abyssal Lotus", "{0}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 8,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 3,
                }),
            )
        }))
}
