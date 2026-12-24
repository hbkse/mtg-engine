use crate::ids::WINDSHAPER_PLANETAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Windshaper Planetar: Flash
// Flying
// When this creature enters during the declare attackers step, for each attacking creature, you may reselect which player or permanent that creature is attacking. (It can't attack its controller or their permanents.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDSHAPER_PLANETAR,
        "Windshaper Planetar",
        "{4}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::DuringStep(Step::DeclareAttackers),
            vec![],
            // Rule 508.7: keeping what it already attacks is not reselecting.
            Effect::ForEachObject {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                effect: Box::new(Effect::ReselectAttacked(Objects::Affected)),
            },
        )
        .with_text("When this creature enters during the declare attackers step, for each attacking creature, you may reselect which player or permanent that creature is attacking. (It can't attack its controller or their permanents.)"),
    )
}
