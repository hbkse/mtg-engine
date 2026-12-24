use crate::ids::HIDEOUS_LAUGHTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Hideous Laughter: All creatures get -2/-2 until end of turn.
// Splice onto Arcane {3}{B}{B} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIDEOUS_LAUGHTER, "Hideous Laughter", "{2}{B}{B}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{3}{B}{B}"))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        )
}
