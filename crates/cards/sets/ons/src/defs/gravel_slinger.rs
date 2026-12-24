use crate::ids::GRAVEL_SLINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gravel Slinger: {T}: This creature deals 1 damage to target attacking or blocking creature.
// Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEL_SLINGER,
        "Gravel Slinger",
        "{3}{W}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target attacking or blocking creature."),
    )
    .with_ability(Ability::morph("{1}{W}"))
}
