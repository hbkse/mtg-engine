use crate::ids::CRYPT_COBRA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Crypt Cobra: Whenever this creature attacks and isn't blocked, defending player gets a poison counter. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_COBRA, "Crypt Cobra", "{3}{B}", &["Snake"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::poison_counters(PlayerRef::DefendingPlayer, 1),
        )
        .with_text("Whenever this creature attacks and isn't blocked, defending player gets a poison counter."),
    )
}
