use crate::ids::VANQUISHERS_BANNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vanquisher's Banner: As this artifact enters, choose a creature type.
// Creatures you control of the chosen type get +1/+1.
// Whenever you cast a creature spell of the chosen type, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VANQUISHERS_BANNER, "Vanquisher's Banner", "{5}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().chosen_type(),
            1,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .chosen_type(),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast a creature spell of the chosen type, draw a card."),
        )
}
