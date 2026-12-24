use crate::helpers::*;
use crate::ids::KLOTHYS_GOD_OF_DESTINY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Klothys, God of Destiny: Indestructible
// As long as your devotion to red and green is less than seven, Klothys isn't a creature.
// At the beginning of your first main phase, exile target card from a graveyard. If it was a land card, add {R} or {G}. Otherwise, you gain 2 life and Klothys deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KLOTHYS_GOD_OF_DESTINY,
        "Klothys, God of Destiny",
        "{1}{R}{G}",
        &["God"],
        4,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Red, Color::Green], 7))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                },
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::produce(ManaProduce::Choice {
                        options: vec![ManaType::Red, ManaType::Green],
                        count: 1,
                    }),
                ]),
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::gain_life(2),
                    damage_each_opponent(2),
                ]),
            ),
        )
        .with_text("At the beginning of your first main phase, exile target card from a graveyard. If it was a land card, add {R} or {G}. Otherwise, you gain 2 life and Klothys deals 2 damage to each opponent."),
    )
}
