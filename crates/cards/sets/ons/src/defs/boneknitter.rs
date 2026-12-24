use crate::helpers::*;
use crate::ids::BONEKNITTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boneknitter: {1}{B}: Regenerate target Zombie.
// Morph {2}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONEKNITTER,
        "Boneknitter",
        "{1}{B}",
        &["Zombie", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![TargetSpec::object(of_type("Zombie"))],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}{B}: Regenerate target Zombie."),
    )
    .with_ability(Ability::morph("{2}{B}"))
}
