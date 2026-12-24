use crate::ids::LIFTED_BY_CLOUDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Lifted by Clouds: Target creature gains flying until end of turn.
// Splice onto Arcane {1}{U} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIFTED_BY_CLOUDS, "Lifted by Clouds", "{2}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{1}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
}
