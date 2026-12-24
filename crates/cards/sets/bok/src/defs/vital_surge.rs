use crate::ids::VITAL_SURGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vital Surge: You gain 3 life.
// Splice onto Arcane {1}{G} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VITAL_SURGE, "Vital Surge", "{1}{G}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{1}{G}"))
        .spell(vec![], Effect::gain_life(3))
}
