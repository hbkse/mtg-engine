use crate::helpers::*;
use crate::ids::OVERLORD_OF_THE_FLOODPITS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Overlord of the Floodpits: Impending 4—{1}{U}{U} (If you cast this spell for its impending cost, it enters with four time counters and isn't a creature until the last is removed. At the beginning of your end step, remove a time counter from it.)
// Flying
// Whenever this permanent enters or attacks, draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERLORD_OF_THE_FLOODPITS,
        "Overlord of the Floodpits",
        "{3}{U}{U}",
        &["Avatar", "Horror"],
        5,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying])
    .impending(4, "{1}{U}{U}")
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(1)]),
        )
        .with_text(
            "Whenever this permanent enters or attacks, draw two cards, then discard a card.",
        ),
    )
}
