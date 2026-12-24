use crate::ids::CURSE_OF_THE_CABAL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Curse of the Cabal: Target player sacrifices half the permanents they control of their choice, rounded down.
// Suspend 2—{2}{B}{B} (Rather than cast this card from your hand, you may pay {2}{B}{B} and exile it with two time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// At the beginning of each player's upkeep, if this card is suspended, that player may sacrifice a permanent of their choice. If the player does, put two time counters on this card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CURSE_OF_THE_CABAL, "Curse of the Cabal", "{9}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::permanent(),
                count: Amount::DividedBy {
                    of: Box::new(Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::permanent().controlled_by(ControllerFilter::TargetPlayer(0))),
                        what: mtg_engine_core::effect::Aggregate::Count,
                    }),
                    divisor: 2,
                    round_up: false,
                },
            },
        )
        .suspend(2, "{2}{B}{B}")
        .with_ability(
            // Works while it's in exile (113.6k), each player's upkeep: the
            // active player is the one who chooses; an intervening "if"
            // (603.4).
            Ability::triggered_in_exile(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::suspended(),
                }),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent(),
                    },
                    then: Some(Box::new(Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::time(),
                        count: Amount::Fixed(2),
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of each player's upkeep, if this card is suspended, that player may sacrifice a permanent of their choice. If the player does, put two time counters on this card."),
        )
}
