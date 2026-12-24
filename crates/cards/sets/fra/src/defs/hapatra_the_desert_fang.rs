use crate::ids::HAPATRA_THE_DESERT_FANG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hapatra, the Desert Fang: When Hapatra enters, for each opponent, put X -1/-1 counters on up to one target creature that player controls, where X is the greatest mana value among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAPATRA_THE_DESERT_FANG,
        "Hapatra, the Desert Fang",
        "{2}{B}{B}{G}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls().one_per_controller()],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                    what: Aggregate::GreatestManaValue,
                },
            },
        )
        .with_text("When Hapatra enters, for each opponent, put X -1/-1 counters on up to one target creature that player controls, where X is the greatest mana value among cards in your graveyard."),
    )
}
