use crate::helpers::*;
use crate::ids::PHARIKA_GOD_OF_AFFLICTION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Pharika, God of Affliction: Indestructible
// As long as your devotion to black and green is less than seven, Pharika isn't a creature.
// {B}{G}: Exile target creature card from a graveyard. Its owner creates a 1/1 black and green Snake enchantment creature token with deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHARIKA_GOD_OF_AFFLICTION,
        "Pharika, God of Affliction",
        "{1}{B}{G}",
        &["God"],
        5,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Black, Color::Green], 7))
    .with_ability(
        Ability::activated(
            vec![mana("{B}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Graveyard).with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::OwnerOfTarget(0),
                    token("jou", token_ids::SNAKE_1_1_BLACK_GREEN),
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_text("{B}{G}: Exile target creature card from a graveyard. Its owner creates a 1/1 black and green Snake enchantment creature token with deathtouch."),
    )
}
