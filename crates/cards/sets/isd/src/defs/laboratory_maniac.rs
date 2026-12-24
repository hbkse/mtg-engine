use crate::ids::LABORATORY_MANIAC;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Laboratory Maniac: If you would draw a card while your library has no cards in it, you win the game instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LABORATORY_MANIAC,
        "Laboratory Maniac",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::AmountEquals {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_library().you_control()),
                    what: Aggregate::Count,
                },
                n: 0,
            }),
            already_drawn: 0,
        },
        // Rule 104.2b: an effect says its controller wins.
        instead: Instead::WinTheGame,
    }))
}
