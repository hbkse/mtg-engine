use crate::helpers::*;
use crate::ids::SNARLING_UNDORAK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Snarling Undorak: {2}{G}: Target Beast creature gets +1/+1 until end of turn.
// Morph {1}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNARLING_UNDORAK,
        "Snarling Undorak",
        "{2}{G}{G}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(creatures_of_type("Beast"))],
            Effect::pump(0, 1, 1),
        )
        .with_text("{2}{G}: Target Beast creature gets +1/+1 until end of turn."),
    )
    .with_ability(Ability::morph("{1}{G}{G}"))
}
