use crate::ids::SUQATA_ASSASSIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Suq'Ata Assassin: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever this creature attacks and isn't blocked, defending player gets a poison counter. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUQATA_ASSASSIN,
        "Suq'Ata Assassin",
        "{1}{B}{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::poison_counters(PlayerRef::DefendingPlayer, 1),
        )
        .with_text("Whenever this creature attacks and isn't blocked, defending player gets a poison counter."),
    )
}
