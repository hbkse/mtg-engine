use crate::ids::PATROLLING_PEACEMAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Patrolling Peacemaker: This creature enters with two +1/+1 counters on it.
// Whenever an opponent commits a crime, proliferate. (They commit a crime if they target an opponent, anything an opponent controls, and/or cards in an opponent's graveyard. To proliferate, you choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATROLLING_PEACEMAKER,
        "Patrolling Peacemaker",
        "{2}{W}",
        &["Robot", "Soldier"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    // Rule 700.13.
    .with_ability(
        Ability::triggered(
            Trigger::commits_crime(Who::Opponent),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever an opponent commits a crime, proliferate."),
    )
}
