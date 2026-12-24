use crate::helpers::*;
use crate::ids::SPICY_OATMEAL_PIZZA;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Spicy Oatmeal Pizza: When this artifact enters, it deals 4 damage to any target and 3 damage to you.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPICY_OATMEAL_PIZZA, "Spicy Oatmeal Pizza", "{2}{R}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Target(0), Amount::Fixed(4)),
                        (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(3)),
                    ],
                )]),
            )
            .with_text(
                "When this artifact enters, it deals 4 damage to any target and 3 damage to you.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        )
}
