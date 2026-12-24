use crate::helpers::*;
use crate::ids::VOIDPOUNCER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Voidpouncer: Devoid (This card has no color.)
// Kicker {2}{C} (You may pay an additional {2}{C} as you cast this spell.)
// If this creature was kicked, it enters with two +1/+1 counters and a trample counter on it and with haste.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(VOIDPOUNCER, "Voidpouncer", "{1}{R}", &["Eldrazi"], 3, 1)
        .devoid()
        .with_ability(Ability::kicker("{2}{C}"));
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(2),
        Ability::Keyword(Keyword::Haste),
    )
    // Rule 122.1b: a trample counter too.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("trample"),
        count: Amount::Fixed(1),
        condition: Some(Condition::Kicked),
    }))
}
