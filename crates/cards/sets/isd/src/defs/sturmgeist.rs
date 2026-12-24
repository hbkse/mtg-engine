use crate::helpers::*;
use crate::ids::STURMGEIST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sturmgeist: Flying
// Sturmgeist's power and toughness are each equal to the number of cards in your hand.
// Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STURMGEIST, "Sturmgeist", "{3}{U}{U}", &["Spirit"], 0, 0)
        .with_keywords(&[Keyword::Flying])
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(ObjectFilter::card_in_hand().you_control()),
                toughness: count(ObjectFilter::card_in_hand().you_control()),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player, draw a card."),
        )
}
