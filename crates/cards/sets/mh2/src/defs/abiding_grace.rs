use crate::helpers::*;
use crate::ids::ABIDING_GRACE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Abiding Grace: At the beginning of your end step, choose one —
// • You gain 1 life.
// • Return target creature card with mana value 1 from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ABIDING_GRACE, "Abiding Grace", "{2}{W}").with_ability(
        Ability::triggered_modal(
            Trigger::your_end_step(),
            None,
            vec![
                (vec![], Effect::gain_life(1)),
                (
                    vec![TargetSpec::object(
                        creature_card_in_your_graveyard().mana_value(1),
                    )],
                    Effect::put_onto_battlefield(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("At the beginning of your end step, choose one —\n• You gain 1 life.\n• Return target creature card with mana value 1 from your graveyard to the battlefield."),
    )
}
