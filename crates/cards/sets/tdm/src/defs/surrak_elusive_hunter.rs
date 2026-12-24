use crate::ids::SURRAK_ELUSIVE_HUNTER;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Surrak, Elusive Hunter: This spell can't be countered.
// Trample
// Whenever a creature you control or a creature spell you control becomes the target of a spell or ability an opponent controls, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURRAK_ELUSIVE_HUNTER,
        "Surrak, Elusive Hunter",
        "{2}{G}",
        &["Human", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::targeted(ObjectFilter::creature().you_control(), Who::Opponent),
                Trigger::targeted(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .you_control(),
                    Who::Opponent,
                ),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control or a creature spell you control becomes the target of a spell or ability an opponent controls, draw a card."),
    )
}
