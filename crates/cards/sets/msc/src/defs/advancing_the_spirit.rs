use crate::ids::ADVANCING_THE_SPIRIT;
use mtg_engine_core::ability::{Ability, KeywordAbility, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Advancing the Spirit: When this enchantment enters, draw a card.
// You may pay {0} rather than pay the power-up cost of the first power-up ability you activate during each of your turns.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ADVANCING_THE_SPIRIT, "Advancing the Spirit", "{2}{G}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        // Rule 118.9: "during each of your turns", so only on your turn.
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::alternative_activation_cost(KeywordAbility::PowerUp, "{0}")
                .first_each_turn(),
        ))
}
