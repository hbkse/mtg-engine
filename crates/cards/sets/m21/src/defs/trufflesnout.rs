use crate::helpers::*;
use crate::ids::TRUFFLESNOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Trufflesnout: When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRUFFLESNOUT, "Trufflesnout", "{2}{G}", &["Boar"], 2, 2).with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one_counter(Objects::This)),
                (vec![], Effect::gain_life(4)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• You gain 4 life."),
    )
}
