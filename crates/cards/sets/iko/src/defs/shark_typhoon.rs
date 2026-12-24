use crate::helpers::*;
use crate::ids::SHARK_TYPHOON;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shark Typhoon: Whenever you cast a noncreature spell, create an X/X blue Shark creature token with flying, where X is that spell's mana value.
// Cycling {X}{1}{U}
// When you cycle this card, create an X/X blue Shark creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHARK_TYPHOON, "Shark Typhoon", "{5}{U}")
    .with_ability(Ability::triggered(
        Trigger::casts(Who::You, noncreature_spell()),
        vec![],
        Effect::sized_tokens(token("iko", token_ids::SHARK_X_X_BLUE), Amount::Fixed(1), Amount::Quantity { of: Objects::Triggering, what: Quantity::ManaValue }),
    )
    .with_text("Whenever you cast a noncreature spell, create an X/X blue Shark creature token with flying, where X is that spell's mana value."))
    .with_ability(Ability::cycling("{X}{1}{U}"))
    .with_ability(Ability::triggered(
        Trigger::CycleThis,
        vec![],
        Effect::sized_tokens(token("iko", token_ids::SHARK_X_X_BLUE), Amount::Fixed(1), Amount::X),
    )
    .with_text("When you cycle this card, create an X/X blue Shark creature token with flying."))
}
