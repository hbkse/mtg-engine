use crate::helpers::*;
use crate::ids::KINBINDING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Kinbinding: Creatures you control get +X/+X, where X is the number of creatures that entered the battlefield under your control this turn.
// At the beginning of combat on your turn, create a 1/1 green and white Kithkin creature token.
pub fn card() -> CardDefinition {
    let entered_this_turn = || Amount::CountEvents {
        // Rule 110.2: under your control as it entered.
        event: EventFilter::enters(ObjectFilter::creature()).by(Who::You),
        window: Window::ThisTurn,
    };
    CardDefinition::enchantment(KINBINDING, "Kinbinding", "{3}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: entered_this_turn(),
            toughness: entered_this_turn(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::create_tokens(token("ecl", token_ids::KITHKIN), 1),
            )
            .with_text("At the beginning of combat on your turn, create a 1/1 green and white Kithkin creature token."),
        )
}
