use crate::helpers::*;
use crate::ids::THRAN_PORTAL;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Thran Portal: This land enters tapped unless you control two or fewer other lands.
// As this land enters, choose a basic land type.
// This land is the chosen type in addition to its other types.
// Mana abilities of this land cost an additional 1 life to activate.
pub fn card() -> CardDefinition {
    CardDefinition::land(THRAN_PORTAL, "Thran Portal")
        .with_subtypes(&["Gate"])
        .with_ability(enters_tapped_unless(Condition::Not(Box::new(
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control()
                        .other(),
                ),
                n: 3,
            },
        ))))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::BasicLandType))
        // Rules 305.7 / 305.6: the chosen basic land type gives it that
        // type's intrinsic mana ability.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }))
        // Rules 602.2b / 605.1a / 119.4: a life payment added to each of
        // its mana abilities' costs.
        .with_ability(Ability::Static(
            StaticAbility::activation_cost_increase(ObjectFilter::attached_self(), "{0}")
                .mana_abilities_only()
                .plus_life(1),
        ))
}
