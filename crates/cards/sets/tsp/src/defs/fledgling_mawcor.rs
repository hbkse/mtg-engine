use crate::ids::FLEDGLING_MAWCOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fledgling Mawcor: Flying
// {T}: This creature deals 1 damage to any target.
// Morph {U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEDGLING_MAWCOR,
        "Fledgling Mawcor",
        "{3}{U}",
        &["Beast"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
    .with_ability(Ability::morph("{U}{U}"))
}
