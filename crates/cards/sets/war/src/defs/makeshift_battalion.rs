use crate::helpers::*;
use crate::ids::MAKESHIFT_BATTALION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Makeshift Battalion: Battalion — Whenever this creature and at least two other creatures attack, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAKESHIFT_BATTALION,
        "Makeshift Battalion",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(
            battalion(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, put a +1/+1 counter on this creature."),
    )
}
