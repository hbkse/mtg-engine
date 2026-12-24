use crate::helpers::*;
use crate::ids::SLOGURK_THE_OVERSLIME;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Slogurk, the Overslime: Trample
// Whenever a land card is put into your graveyard from anywhere, put a +1/+1 counter on Slogurk.
// Remove three +1/+1 counters from Slogurk: Return it to its owner's hand.
// When Slogurk leaves the battlefield, return up to three target land cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLOGURK_THE_OVERSLIME,
        "Slogurk, the Overslime",
        "{1}{G}{U}",
        &["Ooze"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .with(EventPredicate::To(FilterZone::Graveyard))
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .represented_by_card()
                            .with_type(CardType::Land)
                            .you_own(),
                    ),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever a land card is put into your graveyard from anywhere, put a +1/+1 counter on Slogurk."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 3,
            }],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Remove three +1/+1 counters from Slogurk: Return it to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Land)
                    .you_own(),
            )
            .up_to(Amount::Fixed(3))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("When Slogurk leaves the battlefield, return up to three target land cards from your graveyard to your hand."),
    )
}
