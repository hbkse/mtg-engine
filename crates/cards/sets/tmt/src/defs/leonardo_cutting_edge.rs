use crate::ids::LEONARDO_CUTTING_EDGE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Leonardo, Cutting Edge: Sneak {W} (You may cast this spell for {W} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Lifelink
// Whenever you gain life, put a +1/+1 counter on Leonardo.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONARDO_CUTTING_EDGE,
        "Leonardo, Cutting Edge",
        "{1}{W}",
        &["Mutant", "Ninja", "Turtle"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::sneak("{W}"))
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Leonardo."),
    )
}
