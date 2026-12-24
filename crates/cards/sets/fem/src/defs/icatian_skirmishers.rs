use crate::ids::ICATIAN_SKIRMISHERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Icatian Skirmishers: First strike; banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// Whenever this creature attacks, all creatures banded with it gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICATIAN_SKIRMISHERS, "Icatian Skirmishers", "{3}{W}", &["Human", "Soldier"], 1, 1).with_keywords(&[Keyword::FirstStrike, Keyword::Banding]).with_ability(Ability::triggered(Trigger::this_attacks(), vec![], Effect::gain_keyword(Objects::Matching(ObjectFilter::creature().banded_with(ObjectFilter::attached_self())), Keyword::FirstStrike))
 .with_text("Whenever this creature attacks, all creatures banded with it gain first strike until end of turn."))
}
