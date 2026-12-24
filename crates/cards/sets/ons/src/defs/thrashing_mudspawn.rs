use crate::ids::THRASHING_MUDSPAWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thrashing Mudspawn: Whenever this creature is dealt damage, you lose that much life.
// Morph {1}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRASHING_MUDSPAWN,
        "Thrashing Mudspawn",
        "{3}{B}{B}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, you lose that much life."),
    )
    .with_ability(Ability::morph("{1}{B}{B}"))
}
