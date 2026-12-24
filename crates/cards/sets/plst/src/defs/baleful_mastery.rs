use crate::helpers::*;
use crate::ids::BALEFUL_MASTERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Baleful Mastery: You may pay {1}{B} rather than pay this spell's mana cost.
// If the {1}{B} cost was paid, an opponent draws a card.
// Exile target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BALEFUL_MASTERY, "Baleful Mastery", "{3}{B}")
        .with_ability(Ability::alternative_cost(cost("{1}{B}")))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_type(CardType::Planeswalker),
            )],
            Effect::seq(vec![
                Effect::when(
                    Condition::AlternativeCostPaid(AlternativeCost::Printed),
                    Effect::DrawCards {
                        player: PlayerRef::EachOpponent,
                        count: Amount::Fixed(1),
                    },
                ),
                Effect::exile(Objects::Target(0)),
            ]),
        )
}
