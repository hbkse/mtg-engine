use crate::helpers::*;
use crate::ids::ICATIAN_INFANTRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Icatian Infantry: {1}: This creature gains first strike until end of turn.
// {1}: This creature gains banding until end of turn. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICATIAN_INFANTRY,
        "Icatian Infantry",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{1}: This creature gains first strike until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Banding),
        )
        .with_text("{1}: This creature gains banding until end of turn."),
    )
}
