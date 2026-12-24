use crate::ids::SKYSHROUD_VAMPIRE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Vampire: Flying
// Discard a creature card: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_VAMPIRE,
        "Skyshroud Vampire",
        "{3}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Creature),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Discard a creature card: This creature gets +2/+2 until end of turn."),
    )
}
