use crate::ids::FILTHY_CUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Filthy Cur: Whenever this creature is dealt damage, you lose that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FILTHY_CUR, "Filthy Cur", "{1}{B}", &["Dog"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, you lose that much life."),
    )
}
