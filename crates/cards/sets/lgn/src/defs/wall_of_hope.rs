use crate::ids::WALL_OF_HOPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wall of Hope: Defender (This creature can't attack.)
// Whenever this creature is dealt damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_HOPE, "Wall of Hope", "{W}", &["Wall"], 0, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature is dealt damage, you gain that much life."),
        )
}
