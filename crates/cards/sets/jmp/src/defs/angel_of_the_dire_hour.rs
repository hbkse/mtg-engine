use crate::ids::ANGEL_OF_THE_DIRE_HOUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Angel of the Dire Hour: Flash
// Flying
// When this creature enters, if you cast it from your hand, exile all attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_THE_DIRE_HOUR, "Angel of the Dire Hour", "{5}{W}{W}", &["Angel"], 5, 4)
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::CastFromHand,
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::creature().attacking())),
        )
        .with_text("When this creature enters, if you cast it from your hand, exile all attacking creatures."),
    )
}
