use crate::helpers::*;
use crate::ids::GWAIHIR_GREATEST_OF_THE_EAGLES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Gwaihir, Greatest of the Eagles: Flying
// Whenever Gwaihir attacks, target attacking creature gains flying until end of turn.
// At the beginning of each end step, if you gained 3 or more life this turn, create a 3/3 white Bird creature token with flying and "Whenever this token attacks, target attacking creature gains flying until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(GWAIHIR_GREATEST_OF_THE_EAGLES, "Gwaihir, Greatest of the Eagles", "{4}{W}", &["Bird", "Noble"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("Whenever Gwaihir attacks, target attacking creature gains flying until end of turn."),
        )
        .with_ability(
            // Rule 603.4: checked as it triggers and as it resolves.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::life_gained_this_turn(),
                    n: 3,
                },
                vec![],
                Effect::create_tokens(
                    token("ltc", token_ids::BIRD_3_3_WHITE_FLYING_WHENEVER_THIS_CREATURE),
                    1,
                ),
            )
            .with_text("At the beginning of each end step, if you gained 3 or more life this turn, create a 3/3 white Bird creature token with flying and \"Whenever this token attacks, target attacking creature gains flying until end of turn.\""),
        )
}
