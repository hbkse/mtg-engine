use crate::helpers::*;
use crate::ids::SORAYA_THE_FALCONER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Soraya the Falconer: Bird creatures get +1/+1.
// {1}{W}: Target Bird creature gains banding until end of turn. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding a player controls are blocking or being blocked by a creature, that player divides that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SORAYA_THE_FALCONER,
        "Soraya the Falconer",
        "{1}{W}{W}",
        &["Human"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_of_type("Bird"), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(creatures_of_type("Bird"))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Banding),
        )
        .with_text("{1}{W}: Target Bird creature gains banding until end of turn."),
    )
}
