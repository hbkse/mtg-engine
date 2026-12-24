use crate::helpers::*;
use crate::ids::DEATHBRINGER_REGENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deathbringer Regent: Flying
// When this creature enters, if you cast it from your hand and there are five or more other creatures on the battlefield, destroy all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEATHBRINGER_REGENT, "Deathbringer Regent", "{5}{B}{B}", &["Dragon"], 5, 6)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::All(vec![
                Condition::CastFromHand,
                Condition::AmountAtLeast { amount: count(ObjectFilter::creature().other()), n: 5 },
            ]),
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().other())),
        )
        .with_text("When this creature enters, if you cast it from your hand and there are five or more other creatures on the battlefield, destroy all other creatures."),
    )
}
