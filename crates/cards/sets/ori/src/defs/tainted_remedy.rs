use crate::ids::TAINTED_REMEDY;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tainted Remedy: If an opponent would gain life, that player loses that much life instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TAINTED_REMEDY, "Tainted Remedy", "{2}{B}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::Opponent),
            instead: Instead::Effect(Box::new(Effect::LoseLife {
                player: PlayerRef::ThatPlayer,
                amount: Amount::EventAmount,
            })),
        }),
    )
}
