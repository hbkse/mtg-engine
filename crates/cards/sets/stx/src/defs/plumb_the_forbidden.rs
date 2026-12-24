use crate::helpers::*;
use crate::ids::PLUMB_THE_FORBIDDEN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};

// Plumb the Forbidden: As an additional cost to cast this spell, you may sacrifice one or more creatures. When you do, copy this spell for each creature sacrificed this way.
// You draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    let sacrificed = || Amount::Aggregate {
        over: Objects::PaidForCost,
        what: Aggregate::Count,
    };
    CardDefinition::instant(PLUMB_THE_FORBIDDEN, "Plumb the Forbidden", "{1}{B}")
        // Rule 601.2b: none, or one or more.
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            creatures_you_control(),
            0,
        )))
        .with_ability(
            // Rules 601.2h / 603.4: it triggers as the spell is cast, when
            // creatures were sacrificed to cast it.
            Ability::triggered_if(
                Trigger::you_cast_this_spell(),
                Condition::AmountAtLeast {
                    amount: sacrificed(),
                    n: 1,
                },
                vec![],
                Effect::copy_spell(Objects::Triggering).times(sacrificed()),
            )
            .with_text("When you do, copy this spell for each creature sacrificed this way."),
        )
        .spell(
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
}
