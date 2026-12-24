use crate::helpers::*;
use crate::ids::DREAD_TILLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dread Tiller: When this creature enters, put a -1/-1 counter on target creature.
// Whenever a creature with a -1/-1 counter on it dies, you may put a land card from your hand or graveyard onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAD_TILLER,
        "Dread Tiller",
        "{1}{B}{G}",
        &["Scarecrow"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("When this creature enters, put a -1/-1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne)),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandAndGraveyard,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever a creature with a -1/-1 counter on it dies, you may put a land card from your hand or graveyard onto the battlefield tapped."),
    )
}
