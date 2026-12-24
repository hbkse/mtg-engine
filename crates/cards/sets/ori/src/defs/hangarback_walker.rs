use crate::helpers::*;
use crate::ids::HANGARBACK_WALKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hangarback Walker: This creature enters with X +1/+1 counters on it.
// When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying for each +1/+1 counter on this creature.
// {1}, {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANGARBACK_WALKER,
        "Hangarback Walker",
        "{X}{X}",
        &["Construct"],
        0,
        0,
    )
    .also_type(Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        // Rule 603.10a: its counters as it last existed on the battlefield.
        Ability::when_dies(Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("ori", token_ids::THOPTER_1_1_COLORLESS)),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            tapped: false,
            counters: vec![],
            attached_to: None,
        })
        .with_text("When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying for each +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{1}, {T}: Put a +1/+1 counter on this creature."),
    )
}
