use crate::ids::DARU_HEALER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Daru Healer: {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARU_HEALER,
        "Daru Healer",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
    )
    .with_ability(Ability::morph("{W}"))
}
