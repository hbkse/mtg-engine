use crate::helpers::*;
use crate::ids::CONTESTED_WAR_ZONE;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Contested War Zone: Whenever a creature deals combat damage to you, that creature's controller gains control of this land.
// {T}: Add {C}.
// {1}, {T}: Attacking creatures get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(CONTESTED_WAR_ZONE, "Contested War Zone")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature(),
                    Some(true),
                    DamageRecipient::Player(Who::You),
                ),
                vec![],
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::ControllerOf(That::Triggering),
                    until_end_of_turn: false,
                },
            )
            .with_text("Whenever a creature deals combat damage to you, that creature's controller gains control of this land."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                pump_all(
                    ObjectFilter::creature().with(Predicate::Attacking),
                    Amount::Fixed(1),
                ),
            )
            .with_text("{1}, {T}: Attacking creatures get +1/+0 until end of turn."),
        )
}
