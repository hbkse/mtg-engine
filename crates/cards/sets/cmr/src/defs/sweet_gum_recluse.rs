use crate::helpers::*;
use crate::ids::SWEET_GUM_RECLUSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sweet-Gum Recluse: Flash
// Cascade
// Reach
// When this creature enters, put three +1/+1 counters on each of any number of target creatures that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWEET_GUM_RECLUSE,
        "Sweet-Gum Recluse",
        "{4}{G}{G}",
        &["Spider"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::cascade())
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::creature().entered_zone_this_turn()).any_number(),
            ],
            plus_one(Objects::EachTarget, 3),
        )
        .with_text("When this creature enters, put three +1/+1 counters on each of any number of target creatures that entered this turn."),
    )
}
