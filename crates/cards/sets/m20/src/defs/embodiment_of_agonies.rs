use crate::ids::EMBODIMENT_OF_AGONIES;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Embodiment of Agonies: Flying, deathtouch
// This creature enters with a +1/+1 counter on it for each different mana cost among nonland cards in your graveyard. (For example, {2}{B} and {1}{B}{B} are different mana costs.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBODIMENT_OF_AGONIES,
        "Embodiment of Agonies",
        "{1}{B}{B}",
        &["Demon"],
        0,
        0,
    )
    .with_keywords(&[Flying, Deathtouch])
    // Rules 614.1c / 202.1.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_type(CardType::Land),
            ),
            what: Aggregate::DistinctManaCosts,
        },
        condition: None,
    }))
}
