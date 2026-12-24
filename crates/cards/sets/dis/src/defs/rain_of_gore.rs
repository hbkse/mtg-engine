use crate::ids::RAIN_OF_GORE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Rain of Gore: If a spell or ability would cause its controller to gain life, that player loses that much life instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAIN_OF_GORE, "Rain of Gore", "{B}{R}")
        // Rules 614.1a / 119.3: not life gained from lifelink damage
        // (ruling).
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::Any).caused_by_own_spell_or_ability(),
            instead: Instead::Effect(Box::new(Effect::LoseLife {
                player: PlayerRef::ThatPlayer,
                amount: Amount::EventAmount,
            })),
        }))
}
