use crate::helpers::*;
use crate::ids::VALIANT_CHANGELING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Valiant Changeling: This spell costs {1} less to cast for each creature type among creatures you control. This effect can't reduce the amount of mana this spell costs by more than {5}.
// Changeling (This card is every creature type.)
// Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALIANT_CHANGELING,
        "Valiant Changeling",
        "{5}{W}{W}",
        &["Shapeshifter"],
        3,
        3,
    )
    // "By more than {5}": the reduction itself stops at 5.
    .with_ability(Ability::CostsLessBy(Amount::Min(vec![
        Amount::Fixed(5),
        Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctSubtypes(CardType::Creature),
        },
    ])))
    .with_keywords(&[Keyword::Changeling, Keyword::DoubleStrike])
}
