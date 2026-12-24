use crate::ids::SYNDICATE_HEAVY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::turn::Step;

// Syndicate Heavy: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// At the beginning of each end step, if you gained 4 or more life this turn, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(SYNDICATE_HEAVY, "Syndicate Heavy", "{2}{W/B}{W/B}", &["Giant", "Rogue"], 4, 4)
        .with_ability(Ability::extort())
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::life_gained_this_turn(),
                    n: 4,
                },
                vec![],
                Effect::investigate(),
            )
            .with_text("At the beginning of each end step, if you gained 4 or more life this turn, investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
}
