use crate::helpers::*;
use crate::ids::CONCORD_WITH_THE_KAMI;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Concord with the Kami: At the beginning of your end step, choose one or more —
// • Put a +1/+1 counter on target creature with a counter on it.
// • Draw a card if you control an enchanted creature.
// • Create a 1/1 colorless Spirit creature token if you control an equipped creature.
pub fn card() -> CardDefinition {
    // The conditions are judged as it resolves (ruling).
    let modes = vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_any_counter(),
            )],
            plus_counter(0),
        ),
        (
            vec![],
            Effect::when(
                you_control_one(creatures_you_control().enchanted(true)),
                Effect::draw(1),
            ),
        ),
        (
            vec![],
            Effect::when(
                you_control_one(creatures_you_control().equipped(true)),
                Effect::create_tokens(token("nec", token_ids::SPIRIT_1_1_COLORLESS), 1),
            ),
        ),
    ];
    CardDefinition::enchantment(CONCORD_WITH_THE_KAMI,
        "Concord with the Kami", "{3}{G}").with_ability(
        Ability::triggered_modal_choose(Trigger::your_end_step(), None, 3, modes)
            .choosing_at_least(1)
            .with_text("At the beginning of your end step, choose one or more —\n• Put a +1/+1 counter on target creature with a counter on it.\n• Draw a card if you control an enchanted creature.\n• Create a 1/1 colorless Spirit creature token if you control an equipped creature."),
    )
}
