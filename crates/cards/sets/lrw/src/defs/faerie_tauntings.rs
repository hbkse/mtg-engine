use crate::ids::FAERIE_TAUNTINGS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Faerie Tauntings: Whenever you cast a spell during an opponent's turn, you may have each opponent lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FAERIE_TAUNTINGS, "Faerie Tauntings", "{2}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Faerie"])
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(ObjectFilter::spell()),
                Condition::Not(Box::new(Condition::YourTurn)),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("Whenever you cast a spell during an opponent's turn, you may have each opponent lose 1 life."),
        )
}
