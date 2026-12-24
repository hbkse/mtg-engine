use crate::helpers::*;
use crate::ids::GLADEMUSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Glademuse: Whenever a player casts a spell, if it's not their turn, that player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLADEMUSE, "Glademuse", "{2}{G}", &["Beast"], 2, 4).with_ability(
        // Two players: you cast on an opponent's turn, or an opponent casts
        // on yours.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::While {
                    trigger: Box::new(Trigger::casts(Who::You, ObjectFilter::spell())),
                    condition: Condition::Not(Box::new(Condition::YourTurn)),
                },
                Trigger::While {
                    trigger: Box::new(Trigger::casts(Who::Opponent, ObjectFilter::spell())),
                    condition: Condition::YourTurn,
                },
            ]),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever a player casts a spell, if it's not their turn, that player draws a card.",
        ),
    )
}
