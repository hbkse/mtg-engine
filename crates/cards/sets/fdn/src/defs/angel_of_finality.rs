use crate::ids::ANGEL_OF_FINALITY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Angel of Finality: Flying. When this creature enters, exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_FINALITY,
        "Angel of Finality",
        "{3}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            )),
        )
        .with_text("When this creature enters, exile target player's graveyard."),
    )
}
