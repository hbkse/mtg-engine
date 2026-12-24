use crate::ids::BRAIDS_CABAL_MINION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Braids, Cabal Minion: At the beginning of each player's upkeep, that player sacrifices an artifact, creature, or land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAIDS_CABAL_MINION, "Braids, Cabal Minion", "{2}{B}{B}", &["Human", "Minion"], 2, 2)
    .legendary()
    .with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::PlayerSacrifices { player: PlayerRef::Triggering, filter: ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature, CardType::Land]), count: Amount::Fixed(1) }).with_text("At the beginning of each player's upkeep, that player sacrifices an artifact, creature, or land of their choice."))
}
