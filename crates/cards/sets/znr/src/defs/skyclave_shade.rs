use crate::helpers::*;
use crate::ids::SKYCLAVE_SHADE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Skyclave Shade: Kicker {2}{B}
// This creature can't block.
// If this creature was kicked, it enters with two +1/+1 counters on it.
// Landfall — Whenever a land you control enters, if this card is in your graveyard and it's your turn, you may cast it from your graveyard this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYCLAVE_SHADE, "Skyclave Shade", "{1}{B}", &["Shade"], 3, 1)
        .with_ability(Ability::kicker("{2}{B}"))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: Some(Condition::Kicked),
        }))
        .with_ability(
            Ability::triggered_from_graveyard(
                landfall(),
                Some(Condition::YourTurn),
                vec![],
                Effect::MayPlay {
                    what: Objects::This,
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, if this card is in your graveyard and it's your turn, you may cast it from your graveyard this turn."),
        )
}
