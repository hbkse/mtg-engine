use crate::helpers::*;
use crate::ids::BLOODHALL_PRIEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodhall Priest: Whenever this creature enters or attacks, if you have no cards in hand, this creature deals 2 damage to any target.
// Madness {1}{B}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODHALL_PRIEST,
        "Bloodhall Priest",
        "{2}{B}{R}",
        &["Vampire", "Cleric"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_control()),
                n: 1,
            })),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever this creature enters or attacks, if you have no cards in hand, this creature deals 2 damage to any target."),
    )
    .with_ability(Ability::madness("{1}{B}{R}"))
}
