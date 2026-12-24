use crate::helpers::*;
use crate::ids::RADHAS_FIREBRAND;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Radha's Firebrand: Whenever this creature attacks, target creature defending player controls with power less than this creature's power can't block this turn.
// Domain — {5}{R}: This creature gets +2/+2 until end of turn. This ability costs {1} less to activate for each basic land type among lands you control. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADHAS_FIREBRAND,
        "Radha's Firebrand",
        "{1}{R}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .controlled_by(ControllerFilter::DefendingPlayer)
                    .max_power_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                        -1,
                    )),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature attacks, target creature defending player controls with power less than this creature's power can't block this turn."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(domain()),
            once_per_turn: true,
            ..ActivatedAbility::new(vec![mana("{5}{R}")], vec![], Effect::pump_self(2, 2))
        })
        .with_text("Domain — {5}{R}: This creature gets +2/+2 until end of turn. This ability costs {1} less to activate for each basic land type among lands you control. Activate only once each turn."),
    )
}
