use crate::helpers::*;
use crate::ids::MIND_MAGGOTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mind Maggots: When this creature enters, discard any number of creature cards. For each card discarded this way, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIND_MAGGOTS, "Mind Maggots", "{3}{B}", &["Insect"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand()
                            .with_type(CardType::Creature)
                            .you_control(),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::DiscardObjects(Objects::named("chosen")).named("discarded"),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Scaled(Box::new(Amount::named("discarded")), 2),
                    },
                ]),
            )
            .with_text("When this creature enters, discard any number of creature cards. For each card discarded this way, put two +1/+1 counters on this creature."),
        )
}
