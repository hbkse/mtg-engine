use crate::helpers::*;
use crate::ids::WHIPCORDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Whipcorder: {W}, {T}: Tap target creature.
// Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIPCORDER,
        "Whipcorder",
        "{W}{W}",
        &["Human", "Soldier", "Rebel"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
    .with_ability(Ability::morph("{W}"))
}
