use crate::ids::KODAMAS_MIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kodama's Might: Target creature gets +2/+2 until end of turn.
// Splice onto Arcane {G} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(KODAMAS_MIGHT, "Kodama's Might", "{G}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{G}"))
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
}
