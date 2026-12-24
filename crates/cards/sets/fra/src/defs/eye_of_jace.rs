use crate::ids::EYE_OF_JACE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Eye of Jace: At the beginning of your upkeep, surveil 1. Then if there are seven or more cards in your graveyard, sacrifice this artifact, it deals 2 damage to each opponent, and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EYE_OF_JACE, "Eye of Jace", "{1}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::surveil(1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::card_in_graveyard().you_control(),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 7,
                    },
                    Effect::seq(vec![
                        Effect::sacrifice(Objects::This),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: mtg_engine_core::effect::DamageTo::Players(PlayerRef::EachOpponent),
                            amount: Amount::Fixed(2),
                        },
                        Effect::gain_life(2),
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, surveil 1. Then if there are seven or more cards in your graveyard, sacrifice this artifact, it deals 2 damage to each opponent, and you gain 2 life."),
    )
}
