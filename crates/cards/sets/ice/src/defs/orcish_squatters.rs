use crate::ids::ORCISH_SQUATTERS;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Orcish Squatters: Whenever this creature attacks and isn't blocked, you may gain control of target land defending player controls for as long as you control this creature. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_SQUATTERS,
        "Orcish Squatters",
        "{4}{R}",
        &["Orc"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 611.2b: the control lasts while you control this.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::YouControlSource,
                        effect: Box::new(Effect::GainControl {
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            until_end_of_turn: true,
                        }),
                    },
                    // Rule 510.1a.
                    Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                ])),
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may gain control of target land defending player controls for as long as you control this creature. If you do, this creature assigns no combat damage this turn."),
    )
}
