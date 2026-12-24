use crate::helpers::*;
use crate::ids::BATON_OF_MORALE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Baton of Morale: {2}: Target creature gains banding until end of turn. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding a player controls are blocking or being blocked by a creature, that player divides that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BATON_OF_MORALE, "Baton of Morale", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Banding),
        )
        .with_text("{2}: Target creature gains banding until end of turn."),
    )
}
