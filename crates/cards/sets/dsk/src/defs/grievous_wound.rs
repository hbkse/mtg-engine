use crate::ids::GRIEVOUS_WOUND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ControllerFilter;

// Grievous Wound: Enchant player
// Enchanted player can't gain life.
// Whenever enchanted player is dealt damage, they lose half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        GRIEVOUS_WOUND,
        "Grievous Wound",
        "{3}{B}{B}",
        ControllerFilter::Any,
    )
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::EnchantedPlayer,
    )))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EnchantedPlayer,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::EnchantedPlayer)),
                    round_up: true,
                },
            },
        )
        .with_text(
            "Whenever enchanted player is dealt damage, they lose half their life, rounded up.",
        ),
    )
}
