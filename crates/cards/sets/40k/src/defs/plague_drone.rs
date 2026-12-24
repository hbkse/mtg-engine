use crate::ids::PLAGUE_DRONE;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Plague Drone: Flying
// Rot Fly — If an opponent would gain life, that player loses that much life instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUE_DRONE, "Plague Drone", "{3}{B}", &["Demon"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::Opponent),
            instead: Instead::Effect(Box::new(Effect::LoseLife {
                player: PlayerRef::ThatPlayer,
                amount: Amount::EventAmount,
            })),
        }))
}
