use crate::ids::SUNSCOUR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Sunscour: You may exile two white cards from your hand rather than pay this spell's mana cost.
// Destroy all creatures.
pub fn card() -> CardDefinition {
    let white_card = || Cost::ExileMatching(ObjectFilter::card_in_hand().color(Color::White));
    CardDefinition::sorcery(SUNSCOUR, "Sunscour", "{5}{W}{W}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Creature),
            )),
        )
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{0}").unwrap(),
            condition: None,
            additional: vec![white_card(), white_card()],
            spend_only_mana_from: None,
        })
}
