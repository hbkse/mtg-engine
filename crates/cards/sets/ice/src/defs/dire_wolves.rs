use crate::helpers::*;
use crate::ids::DIRE_WOLVES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dire Wolves: This creature has banding as long as you control a Plains. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIRE_WOLVES, "Dire Wolves", "{2}{G}", &["Wolf"], 2, 2).with_ability(
        self_static(
            control_at_least(ObjectFilter::permanent().subtype("Plains"), 1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::banding()),
            },
        ),
    )
}
