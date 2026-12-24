use crate::helpers::*;
use crate::ids::BAGEL_AND_SCHMEAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bagel and Schmear: Share — {W}, {T}, Sacrifice this artifact: Put a +1/+1 counter on up to one target creature. Draw a card. Activate only as a sorcery.
// Nosh — {2}, {T}, Sacrifice this artifact: You gain 3 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BAGEL_AND_SCHMEAR, "Bagel and Schmear", "{1}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    plus_one_counter(Objects::Target(0)),
                    Effect::draw(1),
                ]),
            )
            .with_text("Share — {W}, {T}, Sacrifice this artifact: Put a +1/+1 counter on up to one target creature. Draw a card. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
            )
            .with_text("Nosh — {2}, {T}, Sacrifice this artifact: You gain 3 life and draw a card."),
        )
}
