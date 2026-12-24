use crate::ids::EXQUISITE_BLOOD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Exquisite Blood: Whenever an opponent loses life, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EXQUISITE_BLOOD, "Exquisite Blood", "{4}{B}").with_ability(
        Ability::triggered(
            Trigger::loses_life(Who::Opponent),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever an opponent loses life, you gain that much life."),
    )
}
