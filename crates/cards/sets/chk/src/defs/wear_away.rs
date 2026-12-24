use crate::helpers::*;
use crate::ids::WEAR_AWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Wear Away: Destroy target artifact or enchantment.
// Splice onto Arcane {3}{G} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WEAR_AWAY, "Wear Away", "{G}{G}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{3}{G}"))
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
}
