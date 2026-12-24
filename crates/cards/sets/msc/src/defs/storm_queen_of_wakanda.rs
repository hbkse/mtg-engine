use crate::ids::STORM_QUEEN_OF_WAKANDA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity, That};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Storm, Queen of Wakanda: Flying
// Whenever Storm attacks, until end of turn, another target attacking creature gains flying and gets +X/+0, where X is Storm's power.
// Whenever a creature with flying attacks you, Storm deals damage equal to her power to that creature.
pub fn card() -> CardDefinition {
    let her_power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        STORM_QUEEN_OF_WAKANDA,
        "Storm, Queen of Wakanda",
        "{3}{G}{W}",
        &["Mutant", "Noble", "Hero"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().other(),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::Pump {
                    what: Objects::Target(0),
                    // Rule 107.1b: a negative power gives +0/+0.
                    power: Amount::at_least_zero(her_power()),
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("Whenever Storm attacks, until end of turn, another target attacking creature gains flying and gets +X/+0, where X is Storm's power."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 508.1b: attacking you, not a planeswalker you control.
            Trigger::attacks(
                ObjectFilter::creature()
                    .with_keyword(Keyword::Flying)
                    .attacking_player(ControllerFilter::You),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::That(That::Triggering),
                amount: her_power(),
            },
        )
        .with_text("Whenever a creature with flying attacks you, Storm deals damage equal to her power to that creature."),
    )
}
