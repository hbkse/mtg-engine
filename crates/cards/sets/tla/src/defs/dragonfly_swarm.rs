use crate::helpers::{count, lessons};
use crate::ids::DRAGONFLY_SWARM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dragonfly Swarm: Flying, ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// This creature's power is equal to the number of noncreature, nonland cards in your graveyard.
// When this creature dies, if there's a Lesson card in your graveyard, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONFLY_SWARM,
        "Dragonfly Swarm",
        "{1}{U}{R}",
        &["Dragon", "Insect"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{1}", 0))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land),
            ),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(
        Ability::triggered_if(Trigger::this_dies(), lessons(1), vec![], Effect::draw(1)).with_text(
            "When this creature dies, if there's a Lesson card in your graveyard, draw a card.",
        ),
    )
}
