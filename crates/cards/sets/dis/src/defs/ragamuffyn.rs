use crate::helpers::*;
use crate::ids::RAGAMUFFYN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ragamuffyn: Hellbent — {T}, Sacrifice a creature or land: Draw a card. Activate only if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGAMUFFYN,
        "Ragamuffyn",
        "{2}{B}",
        &["Zombie", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        condition: Some(hellbent()),
        text: Some("Hellbent — {T}, Sacrifice a creature or land: Draw a card. Activate only if you have no cards in hand.".into()),
        ..ActivatedAbility::new(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Creature)
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
    }))
}
