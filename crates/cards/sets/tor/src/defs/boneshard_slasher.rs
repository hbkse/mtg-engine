use crate::helpers::*;
use crate::ids::BONESHARD_SLASHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Boneshard Slasher: Flying
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has "When this creature becomes the target of a spell or ability, sacrifice it."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONESHARD_SLASHER,
        "Boneshard Slasher",
        "{1}{B}",
        &["Horror"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(threshold_pump(2, 2))
    .with_ability(threshold_has(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    ))
}
