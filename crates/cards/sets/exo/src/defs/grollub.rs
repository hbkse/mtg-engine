use crate::ids::GROLLUB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Grollub: Whenever this creature is dealt damage, each opponent gains that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GROLLUB, "Grollub", "{2}{B}", &["Beast"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, each opponent gains that much life."),
    )
}
