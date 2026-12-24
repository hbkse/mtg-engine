use crate::ids::DESPERATE_RITUAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;

// Desperate Ritual: Add {R}{R}{R}.
// Splice onto Arcane {1}{R} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESPERATE_RITUAL, "Desperate Ritual", "{1}{R}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{1}{R}"))
        .spell(
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Red,
                ManaType::Red,
                ManaType::Red,
            ])),
        )
}
