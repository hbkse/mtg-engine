use crate::helpers::*;
use crate::ids::VALKYRIE_HARBINGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::turn::Step;

// Valkyrie Harbinger: Flying
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white Angel creature token with flying and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALKYRIE_HARBINGER,
        "Valkyrie Harbinger",
        "{4}{W}{W}",
        &["Angel", "Cleric"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 4,
            },
            vec![],
            Effect::create_tokens(
                token("khm", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE),
                1,
            ),
        )
        .with_text("At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white Angel creature token with flying and vigilance."),
    )
}
