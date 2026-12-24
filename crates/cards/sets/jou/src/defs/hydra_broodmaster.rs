use crate::helpers::*;
use crate::ids::HYDRA_BROODMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Hydra Broodmaster: {X}{X}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, create X X/X green Hydra creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYDRA_BROODMASTER,
        "Hydra Broodmaster",
        "{4}{G}{G}",
        &["Hydra"],
        7,
        7,
    )
    .with_ability(Ability::monstrosity_x("{X}{X}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            // Rule 701.37c: X is the monstrosity's X.
            Effect::sized_tokens(
                token("jou", token_ids::HYDRA_X_X_GREEN),
                Amount::EventAmount,
                Amount::EventAmount,
            ),
        )
        .with_text(
            "When this creature becomes monstrous, create X X/X green Hydra creature tokens.",
        ),
    )
}
