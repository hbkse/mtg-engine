use crate::ids::SAREVOK_DEATHBRINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Sarevok, Deathbringer: At the beginning of each player's end step, if no permanents left the battlefield this turn, that player loses X life, where X is Sarevok's power.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
    SAREVOK_DEATHBRINGER,
    "Sarevok, Deathbringer",
    "{3}{B}",
    &["Human", "Knight"],
    3,
    4,
)
.legendary()
.with_keywords(&[Keyword::ChooseABackground])
.with_ability(
    Ability::triggered_if(
        Trigger::step_begins(Step::End, Who::Any),
        Condition::Not(Box::new(Condition::happened_this_turn(
            EventFilter::leaves_battlefield(ObjectFilter::permanent()),
        ))),
        vec![],
        // Rule 608.2h: Sarevok's power as it last existed if it has left.
        Effect::LoseLife {
            player: PlayerRef::Triggering,
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
    )
    .with_text("At the beginning of each player's end step, if no permanents left the battlefield this turn, that player loses X life, where X is Sarevok's power."),
)
}
