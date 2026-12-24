use crate::ids::GEV_SCALED_SCORCH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gev, Scaled Scorch: Ward—Pay 2 life.
// Other creatures you control enter with an additional +1/+1 counter on them for each opponent who lost life this turn.
// Whenever you cast a Lizard spell, Gev deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEV_SCALED_SCORCH,
        "Gev, Scaled Scorch",
        "{B}{R}",
        &["Lizard", "Mercenary"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::ward("", 2))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::creature().you_control().other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::Happened {
                event: EventFilter::new(EventKind::LifeLost)
                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                window: Window::ThisTurn,
            }),
        },
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Lizard")),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you cast a Lizard spell, Gev deals 1 damage to target opponent."),
    )
}
