use crate::ids::NESSIAN_ASP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Nessian Asp: Reach
// {6}{G}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NESSIAN_ASP, "Nessian Asp", "{4}{G}", &["Snake"], 4, 5)
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::monstrosity(4, "{6}{G}"))
}
