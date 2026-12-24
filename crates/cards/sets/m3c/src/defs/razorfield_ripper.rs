use crate::helpers::*;
use crate::ids::RAZORFIELD_RIPPER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Razorfield Ripper: Whenever this creature or equipped creature attacks, you get {E} (an energy counter), then it gets +X/+X until end of turn, where X is the amount of {E} you have.
// Reconfigure—Pay {2} or {E}{E}{E}. (Pay {2} or {E}{E}{E}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORFIELD_RIPPER,
        "Razorfield Ripper",
        "{2}{W}",
        &["Equipment", "Rhino"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::attached(),
            ])),
            vec![],
            Effect::seq(vec![
                Effect::energy(PlayerRef::Controller, 1),
                // Rule 608.2h: X once, as it resolves.
                Effect::Pump {
                    what: Objects::Triggering,
                    power: Amount::energy(PlayerRef::Controller),
                    toughness: Amount::energy(PlayerRef::Controller),
                },
            ]),
        )
        .with_text("Whenever this creature or equipped creature attacks, you get {E} (an energy counter), then it gets +X/+X until end of turn, where X is the amount of {E} you have."),
    )
    .with_reconfigure_costs(vec![Cost::OneOf(vec![mana("{2}"), Cost::PayEnergy(3)])])
}
