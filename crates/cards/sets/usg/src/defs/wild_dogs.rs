use crate::ids::WILD_DOGS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Wild Dogs: At the beginning of your upkeep, if a player has more life than each other player, the player with the most life gains control of this creature.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    let difference = |of: PlayerRef, other: PlayerRef| {
        Amount::Minus(
            Box::new(Amount::LifeOf(of)),
            Box::new(Amount::LifeOf(other)),
        )
    };
    CardDefinition::creature(WILD_DOGS, "Wild Dogs", "{G}", &["Dog"], 2, 1)
// Two players: "a player has more life than each other player" is the two life totals differing.
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::Not(Box::new(Condition::AmountEquals { amount: difference(PlayerRef::Controller, PlayerRef::EachOpponent), n: 0 })), vec![], Effect::ForEachPlayer { players: PlayerRef::EachPlayer, effect: Box::new(Effect::when(Condition::AmountAtLeast { amount: difference(PlayerRef::ThatPlayer, PlayerRef::EachOtherThanThatPlayer), n: 1 }, Effect::GainControl { what: Objects::This, player: PlayerRef::ThatPlayer, until_end_of_turn: false })) }).with_text("At the beginning of your upkeep, if a player has more life than each other player, the player with the most life gains control of this creature."))
.with_ability(Ability::cycling("{2}"))
}
