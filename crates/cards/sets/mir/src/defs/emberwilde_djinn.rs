use crate::helpers::*;
use crate::ids::EMBERWILDE_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Emberwilde Djinn: Flying
// At the beginning of each player's upkeep, that player may pay {R}{R} or 2 life. If the player does, they gain control of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERWILDE_DJINN,
        "Emberwilde Djinn",
        "{2}{R}{R}",
        &["Djinn"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ActivePlayer,
                cost: ResolutionCost::OneOf(vec![
                    ResolutionCost::Mana {
                        mana: cost("{R}{R}"),
                        life: 0,
                    },
                    ResolutionCost::Life {
                        amount: Amount::Fixed(2),
                    },
                ]),
                then: Some(Box::new(Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::ActivePlayer,
                    until_end_of_turn: false,
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of each player's upkeep, that player may pay {R}{R} or 2 life. If the player does, they gain control of this creature."),
    )
}
