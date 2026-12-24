use crate::ids::AIR_CULT_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Air-Cult Elemental: Flying
// Whirlwind — When this creature enters, return up to one other target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AIR_CULT_ELEMENTAL, "Air-Cult Elemental", "{4}{U}{U}", &["Elemental"], 2, 5)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
    .with_text("Whirlwind — When this creature enters, return up to one other target creature to its owner's hand."))
}
