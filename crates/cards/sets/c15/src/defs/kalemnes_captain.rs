use crate::helpers::*;
use crate::ids::KALEMNES_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kalemne's Captain: Vigilance
// {5}{W}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, exile all artifacts and enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALEMNES_CAPTAIN,
        "Kalemne's Captain",
        "{3}{W}{W}",
        &["Giant", "Soldier"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::monstrosity(3, "{5}{W}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            Effect::exile(Objects::Matching(artifact_or_enchantment())),
        )
        .with_text("When this creature becomes monstrous, exile all artifacts and enchantments."),
    )
}
