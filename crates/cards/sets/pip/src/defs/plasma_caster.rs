use crate::helpers::*;
use crate::ids::PLASMA_CASTER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plasma Caster: Equipped creature gets +1/+1.
// Whenever equipped creature attacks, you get {E}{E} (two energy counters).
// Pay {E}{E}: Choose target creature that's blocking equipped creature. Flip a coin. If you win the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PLASMA_CASTER, "Plasma Caster", "{1}{R}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::energy(PlayerRef::Controller, 2),
            )
            .with_text("Whenever equipped creature attacks, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(2)],
                vec![TargetSpec::object(
                    ObjectFilter::creature().blocking(ObjectFilter::attached()),
                )],
                Effect::flip_coin(
                    Some(Effect::exile(Objects::Target(0))),
                    Some(Effect::damage(1, 0)),
                ),
            )
            .with_text("Pay {E}{E}: Choose target creature that's blocking equipped creature. Flip a coin. If you win the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it."),
        )
}
