use crate::ids::ARSENAL_THRESHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Arsenal Thresher: As this creature enters, you may reveal any number of other artifact cards from your hand. This creature enters with a +1/+1 counter on it for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARSENAL_THRESHER,
        "Arsenal Thresher",
        "{2}{W/B}{U}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    // Rules 614.12a / 614.1c / 107.1c: the cards stay in hand.
    .with_ability(Ability::as_enters_may_choose_any_number(
        ObjectFilter::card_in_hand()
            .you_own()
            .with_type(CardType::Artifact),
        Effect::seq(vec![
            Effect::Reveal(Objects::named("chosen")).named("revealed"),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Aggregate {
                    over: Objects::named("revealed"),
                    what: Aggregate::Count,
                },
            },
        ]),
    ))
}
