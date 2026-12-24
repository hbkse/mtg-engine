use crate::ids::AURORA_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword, KeywordAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aurora Phoenix: Flying
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom of your library in a random order.)
// Whenever you cast a spell with cascade, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURORA_PHOENIX,
        "Aurora Phoenix",
        "{4}{R}{R}",
        &["Phoenix"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cascade())
    .with_ability(
        // Rule 113.6k: it triggers from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::you_cast(
                ObjectFilter::spell().with_keyword_ability(KeywordAbility::Cascade, true),
            ),
            None,
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Whenever you cast a spell with cascade, return this card from your graveyard to your hand."),
    )
}
