use crate::ids::PSYCHIC_PUPPETRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Psychic Puppetry: You may tap or untap target permanent.
// Splice onto Arcane {U} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHIC_PUPPETRY, "Psychic Puppetry", "{1}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{U}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
}
