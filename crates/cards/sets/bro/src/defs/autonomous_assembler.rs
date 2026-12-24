use crate::helpers::*;
use crate::ids::AUTONOMOUS_ASSEMBLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Autonomous Assembler: Prototype {1}{W} — 2/2 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Vigilance
// {1}, {T}: Put a +1/+1 counter on target Assembly-Worker you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUTONOMOUS_ASSEMBLER,
        "Autonomous Assembler",
        "{5}",
        &["Assembly-Worker"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{1}{W}", 2, 2)
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Assembly-Worker")
                    .you_control(),
            )],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Put a +1/+1 counter on target Assembly-Worker you control."),
    )
}
