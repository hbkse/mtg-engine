use crate::ids::SWAMP_MOSQUITO;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Swamp Mosquito: Flying. Whenever this creature attacks and isn't blocked, defending player gets a poison counter. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SWAMP_MOSQUITO, "Swamp Mosquito", "{1}{B}", &["Insect"], 0, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
                vec![],
                Effect::poison_counters(PlayerRef::DefendingPlayer, 1),
            )
            .with_text("Whenever this creature attacks and isn't blocked, defending player gets a poison counter."),
        )
}
