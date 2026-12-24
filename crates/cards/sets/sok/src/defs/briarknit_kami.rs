use crate::helpers::*;
use crate::ids::BRIARKNIT_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Briarknit Kami: Whenever you cast a Spirit or Arcane spell, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIARKNIT_KAMI,
        "Briarknit Kami",
        "{3}{G}{G}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            you_cast_spirit_or_arcane(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text(
            "Whenever you cast a Spirit or Arcane spell, put a +1/+1 counter on target creature.",
        ),
    )
}
