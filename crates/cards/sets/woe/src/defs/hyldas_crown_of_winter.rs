use crate::helpers::*;
use crate::ids::HYLDAS_CROWN_OF_WINTER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hylda's Crown of Winter: {1}, {T}: Tap target creature. This ability costs {1} less to activate during your turn.
// {3}, Sacrifice Hylda's Crown of Winter: Draw a card for each tapped creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HYLDAS_CROWN_OF_WINTER, "Hylda's Crown of Winter", "{3}")
        .legendary()
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(Amount::IfElse {
                    condition: Box::new(Condition::YourTurn),
                    then: Box::new(Amount::Fixed(1)),
                    otherwise: Box::new(Amount::Fixed(0)),
                }),
                ..ActivatedAbility::new(
                    vec![mana("{1}"), Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                )
            })
            .with_text("{1}, {T}: Tap target creature. This ability costs {1} less to activate during your turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::SacrificeThis],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(ObjectFilter::creature().opponent_controls().tapped(true)),
                },
            )
            .with_text("{3}, Sacrifice Hylda's Crown of Winter: Draw a card for each tapped creature your opponents control."),
        )
}
