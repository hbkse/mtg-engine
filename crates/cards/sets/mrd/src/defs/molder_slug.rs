use crate::helpers::*;
use crate::ids::MOLDER_SLUG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::turn::Step;

// Molder Slug: At the beginning of each player's upkeep, that player sacrifices an artifact of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLDER_SLUG, "Molder Slug", "{3}{G}{G}", &["Slug", "Beast"], 4, 6)
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::PlayerSacrifices { player: PlayerRef::Triggering, filter: artifact(), count: Amount::Fixed(1) }).with_text("At the beginning of each player's upkeep, that player sacrifices an artifact of their choice."))
}
