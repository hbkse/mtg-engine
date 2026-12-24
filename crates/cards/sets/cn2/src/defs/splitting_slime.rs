use crate::helpers::*;
use crate::ids::SPLITTING_SLIME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Splitting Slime: {4}{G}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, create a token that's a copy of this creature. (The token has no counters and isn't monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLITTING_SLIME,
        "Splitting Slime",
        "{3}{G}{G}",
        &["Ooze"],
        3,
        3,
    )
    .with_ability(Ability::monstrosity(3, "{4}{G}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            token_copy(Objects::This, Default::default()),
        )
        .with_text("When this creature becomes monstrous, create a token that's a copy of this creature. (The token has no counters and isn't monstrous.)"),
    )
}
