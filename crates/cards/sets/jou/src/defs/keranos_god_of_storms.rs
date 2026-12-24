use crate::helpers::*;
use crate::ids::KERANOS_GOD_OF_STORMS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keranos, God of Storms: Indestructible
// As long as your devotion to blue and red is less than seven, Keranos isn't a creature.
// Reveal the first card you draw on each of your turns. Whenever you reveal a land card this way, draw a card. Whenever you reveal a nonland card this way, Keranos deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KERANOS_GOD_OF_STORMS,
        "Keranos, God of Storms",
        "{3}{U}{R}",
        &["God"],
        6,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Blue, Color::Red], 7))
    // Rules 603.11 / 607.2h: the static ability and the triggered abilities
    // in its paragraph are linked.
    .with_ability(Ability::Static(StaticAbility::RevealFirstDrawEachTurn))
    .with_ability(
        Ability::triggered(
            Trigger::revealed_this_way(ObjectFilter::card_in_hand().with_type(CardType::Land)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you reveal a land card this way, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::revealed_this_way(ObjectFilter::card_in_hand().not_type(CardType::Land)),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
        )
        .with_text(
            "Whenever you reveal a nonland card this way, Keranos deals 3 damage to any target.",
        ),
    )
}
