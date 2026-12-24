use crate::ids::INTO_THE_FRAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Into the Fray: Target creature attacks this turn if able.
// Splice onto Arcane {R} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTO_THE_FRAY, "Into the Fray", "{R}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{R}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
        )
}
