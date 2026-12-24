use crate::helpers::*;
use crate::ids::VORACIOUS_BROOD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Voracious Brood: This creature enters with a +1/+1 counter on it for each creature card in your graveyard.
// Whenever one or more creature cards are put into your graveyard from anywhere, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VORACIOUS_BROOD, "Voracious Brood", "{2}{G}", &["Alien", "Insect"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: count(creature_card_in_your_graveyard()),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Any)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .you_own()
                                .token(false),
                        ),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever one or more creature cards are put into your graveyard from anywhere, put that many +1/+1 counters on this creature."),
        )
}
