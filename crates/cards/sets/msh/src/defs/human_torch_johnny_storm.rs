use crate::helpers::*;
use crate::ids::HUMAN_TORCH_JOHNNY_STORM;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Human Torch, Johnny Storm: Flying
// Whenever you draw a card, if you control another Hero, Human Torch deals 1 damage to target opponent.
// Power-up — {6}{R}: Put three +1/+1 counters on Human Torch. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUMAN_TORCH_JOHNNY_STORM,
        "Human Torch, Johnny Storm",
        "{2}{R}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::draws(Who::You, None),
            control_at_least(ObjectFilter::permanent().subtype("Hero").other(), 1),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you draw a card, if you control another Hero, Human Torch deals 1 damage to target opponent."),
    )
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(cost("{6}{R}"))],
            vec![],
            Effect::plus_one_counters_on_self(3),
        )
        .with_text("Power-up — {6}{R}: Put three +1/+1 counters on Human Torch."),
    )
}
