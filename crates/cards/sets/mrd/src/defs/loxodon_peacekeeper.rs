use crate::ids::LOXODON_PEACEKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Loxodon Peacekeeper: At the beginning of your upkeep, the player with the lowest life total gains control of this creature. If two or more players are tied for lowest life total, you choose one of them, and that player gains control of this creature.
pub fn card() -> CardDefinition {
    // `a` has more life than `b`.
    let lower = |a: PlayerRef, b: PlayerRef| Condition::AmountAtLeast {
        amount: Amount::Minus(Box::new(Amount::LifeOf(a)), Box::new(Amount::LifeOf(b))),
        n: 1,
    };
    let give = |player| Effect::GainControl {
        what: Objects::This,
        player,
        until_end_of_turn: false,
    };
    CardDefinition::creature(LOXODON_PEACEKEEPER, "Loxodon Peacekeeper", "{1}{W}", &["Elephant", "Soldier"], 4, 4)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::if_else(
    lower(PlayerRef::EachOpponent, PlayerRef::Controller),
    give(PlayerRef::Controller),
    Effect::if_else(lower(PlayerRef::Controller, PlayerRef::EachOpponent), give(PlayerRef::EachOpponent),
        // Tied: you choose one of the two.
        Effect::ChoiceOf(vec![give(PlayerRef::Controller).worded("You gain control of this creature"), give(PlayerRef::EachOpponent).worded("Your opponent gains control of this creature")])),
)).with_text("At the beginning of your upkeep, the player with the lowest life total gains control of this creature. If two or more players are tied for lowest life total, you choose one of them, and that player gains control of this creature."))
}
