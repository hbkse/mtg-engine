use crate::helpers::*;
use crate::ids::GIMLI_COUNTER_OF_KILLS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef, That};

// Gimli, Counter of Kills: Trample
// Whenever a creature an opponent controls dies, Gimli deals 1 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIMLI_COUNTER_OF_KILLS, "Gimli, Counter of Kills", "{3}{R}", &["Dwarf", "Warrior"], 4, 3)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creature()),
            vec![],
            Effect::damage(
                1,
                DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
            ),
        )
        .with_text("Whenever a creature an opponent controls dies, Gimli deals 1 damage to that creature's controller."),
    )
}
