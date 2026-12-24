use crate::helpers::*;
use crate::ids::WARD_OF_BONES;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ward of Bones: Each opponent who controls more creatures than you can't cast creature spells. The same is true for artifacts and enchantments.
// Each opponent who controls more lands than you can't play lands.
pub fn card() -> CardDefinition {
    // "An opponent controls more [permanents of this type] than you".
    let opponent_has_more = |filter: ObjectFilter| Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(filter.clone().controlled_by_that_player())),
                Box::new(count(filter.you_control())),
            ),
            n: 1,
        }),
    };
    let permanents = |t: CardType| ObjectFilter::permanent().with_type(t);
    // Two players: the one opponent who controls more is the only one the
    // prohibition could name, so it is stated for opponents while it holds.
    let cant_cast = |t: CardType| {
        Ability::as_long_as(
            opponent_has_more(permanents(t)),
            StaticAbility::CantCast {
                spells: ObjectFilter::spell().with_type(t),
                casters: Who::Opponent,
            },
        )
    };
    CardDefinition::artifact(WARD_OF_BONES, "Ward of Bones", "{6}")
        .with_ability(cant_cast(CardType::Creature))
        .with_ability(cant_cast(CardType::Artifact))
        .with_ability(cant_cast(CardType::Enchantment))
        .with_ability(Ability::as_long_as(
            opponent_has_more(permanents(CardType::Land)),
            StaticAbility::cant_play_lands(Who::Opponent),
        ))
}
