use crate::helpers::*;
use crate::ids::ZOMBIE_TRAILBLAZER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zombie Trailblazer: Tap an untapped Zombie you control: Target land becomes a Swamp until end of turn.
// Tap an untapped Zombie you control: Target creature gains swampwalk until end of turn. (It can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    let zombie =
        || Cost::tap_matching(ObjectFilter::permanent().subtype("Zombie").you_control(), 1);
    CardDefinition::creature(ZOMBIE_TRAILBLAZER, "Zombie Trailblazer", "{B}{B}{B}", &["Zombie", "Scout"], 2, 2)
    .with_ability(Ability::activated(vec![zombie()], vec![target_land()], Effect::until_end_of_turn(Objects::Target(0), land_of_type("Swamp"))).with_text("Tap an untapped Zombie you control: Target land becomes a Swamp until end of turn."))
    .with_ability(Ability::activated(vec![zombie()], vec![TargetSpec::creature()], Effect::gain_keyword(Objects::Target(0), Keyword::Swampwalk)).with_text("Tap an untapped Zombie you control: Target creature gains swampwalk until end of turn."))
}
