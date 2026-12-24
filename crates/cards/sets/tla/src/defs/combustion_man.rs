use crate::ids::COMBUSTION_MAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Combustion Man: Whenever Combustion Man attacks, destroy target permanent unless its controller has Combustion Man deal damage to them equal to his power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBUSTION_MAN,
        "Combustion Man",
        "{3}{R}{R}",
        &["Human", "Assassin"],
        4,
        6,
    )
    .legendary()
    .with_ability(
        // Rule 608.2d: the permanent's controller chooses as it resolves.
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::permanent()],
            Effect::ChosenBy {
                chooser: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    },
                    Effect::Destroy(Objects::Target(0)),
                ])),
            },
        )
        .with_text("Whenever Combustion Man attacks, destroy target permanent unless its controller has Combustion Man deal damage to them equal to his power."),
    )
}
