use crate::helpers::*;
use crate::ids::SPIRITUAL_VISIT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spiritual Visit: Create a 1/1 colorless Spirit creature token.
// Splice onto Arcane {W} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIRITUAL_VISIT, "Spiritual Visit", "{W}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{W}"))
        .spell(
            vec![],
            Effect::create_tokens(token("sok", token_ids::SPIRIT_1_1_COLORLESS), 1),
        )
}
