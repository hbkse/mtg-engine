use crate::helpers::*;
use crate::ids::RINGWRAITHS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ringwraiths: When this creature enters, target creature an opponent controls gets -3/-3 until end of turn. If that creature is legendary, its controller loses 3 life.
// When the Ring tempts you, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RINGWRAITHS, "Ringwraiths", "{4}{B}{B}", &["Wraith", "Knight"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::pump(0, -3, -3),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().supertype(Supertype::Legendary),
                        },
                        lose(3, PlayerRef::ControllerOfTarget(0)),
                    ),
                ]),
            )
            .with_text("When this creature enters, target creature an opponent controls gets -3/-3 until end of turn. If that creature is legendary, its controller loses 3 life."),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::ring_tempts_you(),
                None,
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When the Ring tempts you, return this card from your graveyard to your hand."),
        )
}
