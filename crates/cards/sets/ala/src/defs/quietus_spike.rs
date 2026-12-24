use crate::ids::QUIETUS_SPIKE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Quietus Spike: Equipped creature has deathtouch.
// Whenever equipped creature deals combat damage to a player, that player loses half their life, rounded up.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(QUIETUS_SPIKE, "Quietus Spike", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Deathtouch))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                        round_up: true,
                    },
                },
            )
            .with_text("Whenever equipped creature deals combat damage to a player, that player loses half their life, rounded up."),
        )
        .with_ability(Ability::equip("{3}"))
}
