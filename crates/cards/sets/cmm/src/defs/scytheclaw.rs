use crate::helpers::*;
use crate::ids::SCYTHECLAW;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scytheclaw: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1.
// Whenever equipped creature deals combat damage to a player, that player loses half their life, rounded up.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SCYTHECLAW, "Scytheclaw", "{5}", "{3}")
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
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
}
