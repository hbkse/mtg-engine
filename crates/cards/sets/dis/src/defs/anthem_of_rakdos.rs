use crate::helpers::*;
use crate::ids::ANTHEM_OF_RAKDOS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Anthem of Rakdos: Whenever a creature you control attacks, it gets +2/+0 until end of turn and this enchantment deals 1 damage to you.
// Hellbent — As long as you have no cards in hand, if a source you control would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANTHEM_OF_RAKDOS, "Anthem of Rakdos", "{2}{B}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                Effect::seq(vec![
                    Effect::pump(Objects::Triggering, 2, 0),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: 1.into(),
                    },
                ]),
            )
            .with_text("Whenever a creature you control attacks, it gets +2/+0 until end of turn and this enchantment deals 1 damage to you."),
        )
        .with_ability(Ability::as_long_as(
            hellbent(),
            StaticAbility::Replace {
                event: ProposedEvent::damage_dealt(
                    ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    None,
                    None,
                ),
                instead: Instead::Double,
            },
        ))
}
