use crate::helpers::ice_age::may_pay;
use crate::helpers::*;
use crate::ids::CENTAUR_VINECRASHER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Centaur Vinecrasher: Trample
// This creature enters with a number of +1/+1 counters on it equal to the number of land cards in all graveyards.
// Whenever a land card is put into a graveyard from anywhere, you may pay {G}{G}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CENTAUR_VINECRASHER, "Centaur Vinecrasher", "{3}{G}", &["Plant", "Centaur"], 1, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: count(ObjectFilter::card_in_graveyard().with_type(CardType::Land)),
            condition: None,
        }))
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Graveyard)
                                .with_type(CardType::Land)
                                .token(false),
                        ),
                ),
                None,
                vec![],
                may_pay("{G}{G}", Effect::ReturnToHand(Objects::This)),
            )
            .with_text("Whenever a land card is put into a graveyard from anywhere, you may pay {G}{G}. If you do, return this card from your graveyard to your hand."),
        )
}
