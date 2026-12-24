use crate::helpers::*;
use crate::ids::INNOCENCE_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Innocence Kami: {W}, {T}: Tap target creature.
// Whenever you cast a Spirit or Arcane spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNOCENCE_KAMI,
        "Innocence Kami",
        "{3}{W}{W}",
        &["Spirit"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
    .with_ability(
        Ability::triggered(
            you_cast_spirit_or_arcane(),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a Spirit or Arcane spell, untap this creature."),
    )
}
