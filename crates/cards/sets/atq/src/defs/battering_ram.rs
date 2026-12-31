use crate::ids::BATTERING_RAM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Battering Ram: At the beginning of combat on your turn, this creature gains banding until end of combat. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's blocking.)
// Whenever this creature becomes blocked by a Wall, destroy that Wall at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTERING_RAM, "Battering Ram", "{2}", &["Construct"], 1, 1).also_type(CardType::Artifact).with_ability(Ability::triggered(Trigger::step_begins(Step::BeginningOfCombat, Who::You), vec![],
 Effect::UntilEndOfCombat(Box::new(Effect::gain_keyword(Objects::This, Keyword::Banding))))
 .with_text("At the beginning of combat on your turn, this creature gains banding until end of combat."))
.with_ability(Ability::triggered(Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: Some(ObjectFilter::permanent().subtype("Wall")) }, vec![],
 Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)))
 .with_text("Whenever this creature becomes blocked by a Wall, destroy that Wall at end of combat."))
}
