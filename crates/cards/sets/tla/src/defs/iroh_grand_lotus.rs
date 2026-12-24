use crate::ids::IROH_GRAND_LOTUS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Iroh, Grand Lotus: Firebending 2
// During your turn, each non-Lesson instant and sorcery card in your graveyard has flashback. The flashback cost is equal to that card's mana cost. (You may cast a card from your graveyard for its flashback cost. Then exile it.)
// During your turn, each Lesson card in your graveyard has flashback {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IROH_GRAND_LOTUS,
        "Iroh, Grand Lotus",
        "{3}{G}{U}{R}",
        &["Human", "Noble", "Ally"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::firebending(2))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::YourTurn,
        ability: Box::new(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .not_subtype("Lesson"),
            ability: Box::new(Ability::flashback_equal_to_mana_cost()),
        }),
    }))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::YourTurn,
        ability: Box::new(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .subtype("Lesson"),
            ability: Box::new(Ability::flashback("{1}")),
        }),
    }))
}
