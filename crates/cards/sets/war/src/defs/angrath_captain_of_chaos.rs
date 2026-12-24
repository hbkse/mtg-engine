use crate::helpers::*;
use crate::ids::ANGRATH_CAPTAIN_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Angrath, Captain of Chaos: Creatures you control have menace.
// −2: Amass Zombies 2.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ANGRATH_CAPTAIN_OF_CHAOS,
        "Angrath, Captain of Chaos",
        "{2}{B/R}{B/R}",
        "Angrath",
        5,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Menace))
    .with_ability(
        Ability::loyalty(-2, vec![], Effect::amass_you("Zombie", 2))
            .with_text("−2: Amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)"),
    )
}
