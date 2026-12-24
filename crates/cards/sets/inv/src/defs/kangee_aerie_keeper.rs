use crate::helpers::*;
use crate::ids::KANGEE_AERIE_KEEPER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Kangee, Aerie Keeper: Kicker {X}{2} (You may pay an additional {X}{2} as you cast this spell.)
// Flying
// When Kangee enters, if it was kicked, put X feather counters on it.
// Other Bird creatures get +1/+1 for each feather counter on Kangee.
pub fn card() -> CardDefinition {
    let feathers = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("feather")),
    };
    CardDefinition::creature(
        KANGEE_AERIE_KEEPER,
        "Kangee, Aerie Keeper",
        "{2}{W}{U}",
        &["Bird", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::kicker("{X}{2}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: named("feather"),
                count: Amount::X,
            },
        )
        .with_text("When Kangee enters, if it was kicked, put X feather counters on it."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().subtype("Bird").other(),
        power: feathers(),
        toughness: feathers(),
    }))
}
