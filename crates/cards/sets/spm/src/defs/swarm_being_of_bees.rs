use crate::ids::SWARM_BEING_OF_BEES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Swarm, Being of Bees: Flash
// Flying
// Mayhem {B} (You may cast this card from your graveyard for {B} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWARM_BEING_OF_BEES,
        "Swarm, Being of Bees",
        "{2}{B}",
        &["Insect", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::mayhem("{B}"))
}
