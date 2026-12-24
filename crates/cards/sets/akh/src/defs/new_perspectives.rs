use crate::helpers::*;
use crate::ids::NEW_PERSPECTIVES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// When this enchantment enters, draw three cards.
// As long as you have seven or more cards in hand, you may pay {0} rather than pay cycling costs.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NEW_PERSPECTIVES, "New Perspectives", "{5}{U}")
        .with_ability(
            Ability::when_enters(Effect::draw(3))
                .with_text("When this enchantment enters, draw three cards."),
        )
        // Rule 118.9: an alternative cost for cycling (702.29a).
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_own()),
                n: 7,
            },
            StaticAbility::alternative_activation_cost(KeywordAbility::Cycling, "{0}"),
        ))
}
