use crate::ids::SKYSHOOTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skyshooter: Reach (This creature can block creatures with flying.)
// {T}, Sacrifice this creature: Destroy target attacking or blocking creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSHOOTER, "Skyshooter", "{1}{G}", &["Centaur", "Archer"], 1, 2)
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::creature().in_combat().with_keyword(Keyword::Flying))], Effect::Destroy(Objects::Target(0))).with_text("{T}, Sacrifice this creature: Destroy target attacking or blocking creature with flying."))
}
