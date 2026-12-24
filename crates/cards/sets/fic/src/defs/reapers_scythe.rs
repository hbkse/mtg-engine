use crate::helpers::*;
use crate::ids::REAPERS_SCYTHE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Reaper's Scythe: Job select
// At the beginning of your end step, put a soul counter on this Equipment for each player who lost life this turn.
// Equipped creature gets +1/+1 for each soul counter on this Equipment and is an Assassin in addition to its other types.
// Death Sickle — Equip {2}
pub fn card() -> CardDefinition {
    let souls = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("soul")),
    };
    CardDefinition::equipment(REAPERS_SCYTHE, "Reaper's Scythe", "{2}{B}", "{2}")
        .with_ability(Ability::job_select())
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("soul"),
                    count: Amount::CountPlayers {
                        players: PlayerRef::EachPlayer,
                        condition: Box::new(Condition::Happened {
                            event: EventFilter::new(EventKind::LifeLost)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisTurn,
                        }),
                    },
                },
            )
            .with_text("At the beginning of your end step, put a soul counter on this Equipment for each player who lost life this turn."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: souls(),
            toughness: souls(),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Assassin"]),
            ..Default::default()
        }))
}
