use crate::helpers::*;
use crate::ids::BEAST_WALKERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Beast Walkers: {G}: This creature gains banding until end of turn. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEAST_WALKERS,
        "Beast Walkers",
        "{1}{W}{W}",
        &["Human", "Beast", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Banding),
        )
        .with_text("{G}: This creature gains banding until end of turn."),
    )
}
