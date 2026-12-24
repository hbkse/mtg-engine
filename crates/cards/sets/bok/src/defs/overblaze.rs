use crate::ids::OVERBLAZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Overblaze: Each time target permanent would deal damage to a permanent or player this turn, it deals double that damage to that permanent or player instead.
// Splice onto Arcane {2}{R}{R} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERBLAZE, "Overblaze", "{3}{R}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{2}{R}{R}"))
        .spell(
            vec![TargetSpec::permanent()],
            DamageShield::dealt_by(Objects::Target(0)).double().effect(),
        )
}
