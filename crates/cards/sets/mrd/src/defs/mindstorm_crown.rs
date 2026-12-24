use crate::ids::MINDSTORM_CROWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Mindstorm Crown: At the beginning of your upkeep, draw a card if you had no cards in hand at the beginning of this turn. If you had a card in hand, this artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINDSTORM_CROWN, "Mindstorm Crown", "{3}")
.with_ability(Ability::triggered(
    Trigger::your_upkeep(),
    vec![],
    Effect::if_else(
        Condition::AmountAtLeast { amount: Amount::HandAsTurnBegan(PlayerRef::Controller), n: 1 },
        Effect::damage(1, DamageTo::Players(PlayerRef::Controller)),
        Effect::draw(1),
    ),
).with_text("At the beginning of your upkeep, draw a card if you had no cards in hand at the beginning of this turn. If you had a card in hand, this artifact deals 1 damage to you."))
}
