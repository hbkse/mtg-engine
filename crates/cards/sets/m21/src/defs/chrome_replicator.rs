use crate::helpers::*;
use crate::ids::CHROME_REPLICATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Chrome Replicator: When this creature enters, if you control two or more nonland, nontoken permanents with the same name as one another, create a 4/4 colorless Construct artifact creature token.
pub fn card() -> CardDefinition {
    let permanents = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .not_type(Land)
                .token(false)
                .you_control(),
        )
    };
    // Two of them share a name exactly when there are more of them than
    // names among them (rule 201.2).
    let same_name = Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::Aggregate {
                over: permanents(),
                what: Aggregate::Count,
            }),
            Box::new(Amount::Aggregate {
                over: permanents(),
                what: Aggregate::DistinctNames,
            }),
        ),
        n: 1,
    };
    CardDefinition::creature(
        CHROME_REPLICATOR,
        "Chrome Replicator",
        "{5}",
        &["Construct"],
        4,
        4,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            same_name,
            vec![],
            Effect::create_tokens(token("m21", token_ids::CONSTRUCT_4_4_COLORLESS_ARTIFACT), 1),
        )
        .with_text("When this creature enters, if you control two or more nonland, nontoken permanents with the same name as one another, create a 4/4 colorless Construct artifact creature token."),
    )
}
