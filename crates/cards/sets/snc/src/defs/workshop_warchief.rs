use crate::helpers::*;
use crate::ids::WORKSHOP_WARCHIEF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Workshop Warchief: Trample
// When this creature enters, you gain 3 life.
// When this creature dies, create a 4/4 green Rhino Warrior creature token.
// Blitz {4}{G}{G} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORKSHOP_WARCHIEF,
        "Workshop Warchief",
        "{3}{G}{G}",
        &["Rhino", "Warrior"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("snc", token_ids::RHINO_WARRIOR),
            1,
        ))
        .with_text("When this creature dies, create a 4/4 green Rhino Warrior creature token."),
    )
    .blitz("{4}{G}{G}")
}
