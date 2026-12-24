use crate::helpers::*;
use crate::ids::MJOLNIR_STORM_HAMMER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Mjölnir, Storm Hammer: When Mjölnir enters, attach it to target legendary creature you control.
// Whenever equipped creature attacks, tap target creature defending player controls and put a stun counter on it. Then Mjölnir deals damage to each opponent equal to the number of tapped creatures that opponent controls.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MJOLNIR_STORM_HAMMER, "Mjölnir, Storm Hammer", "{4}", "{4}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    creatures_you_control().supertype(Supertype::Legendary),
                )],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When Mjölnir enters, attach it to target legendary creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::seq(vec![
                    tap_and_stun(Objects::Target(0)),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: count(ObjectFilter::creature().tapped(true).opponent_controls()),
                    },
                ]),
            )
            .with_text("Whenever equipped creature attacks, tap target creature defending player controls and put a stun counter on it. Then Mjölnir deals damage to each opponent equal to the number of tapped creatures that opponent controls."),
        )
}
