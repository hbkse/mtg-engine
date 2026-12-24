use crate::helpers::*;
use crate::ids::RELIC_GOLEM;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relic Golem: This creature can't attack or block unless an opponent has eight or more cards in their graveyard.
// {2}, {T}: Target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RELIC_GOLEM, "Relic Golem", "{3}", &["Golem"], 6, 6)
        .also_type(CardType::Artifact)
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(opponent_has_eight_in_graveyard())),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttackOrBlock,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            )
            .with_text("{2}, {T}: Target player mills two cards."),
        )
}
