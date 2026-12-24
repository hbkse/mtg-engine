use crate::helpers::*;
use crate::ids::MYOJIN_OF_BLOOMING_DAWN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Myojin of Blooming Dawn: Myojin of Blooming Dawn enters with an indestructible counter on it if you cast it from your hand.
// Remove an indestructible counter from Myojin of Blooming Dawn: Create a 1/1 colorless Spirit creature token for each permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_BLOOMING_DAWN,
        "Myojin of Blooming Dawn",
        "{5}{W}{W}{W}",
        &["Spirit"],
        4,
        6,
    )
    .legendary()
    // Rule 614.1c; an indestructible counter gives the keyword (122.1b).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("indestructible"),
        count: Amount::Fixed(1),
        condition: Some(Condition::CastFromHand),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("indestructible"),
                count: 1,
            }],
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("nec", token_ids::SPIRIT_1_1_COLORLESS),
                count(ObjectFilter::permanent().you_control()),
            ),
        )
        .with_text("Remove an indestructible counter from Myojin of Blooming Dawn: Create a 1/1 colorless Spirit creature token for each permanent you control."),
    )
}
