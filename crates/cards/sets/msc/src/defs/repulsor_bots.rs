use crate::helpers::*;
use crate::ids::REPULSOR_BOTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Repulsor Bots: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, return up to two other target artifacts and/or creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REPULSOR_BOTS, "Repulsor Bots", "{4}{U}{U}", &["Robot", "Hero"], 4, 4)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(
    Trigger::this_enters(),
    vec![TargetSpec::object(artifact_or_creature()).other().up_to(Amount::Fixed(2))],
    Effect::ReturnToHand(Objects::EachTarget),
).with_text("When this creature enters, return up to two other target artifacts and/or creatures to their owners' hands."))
}
