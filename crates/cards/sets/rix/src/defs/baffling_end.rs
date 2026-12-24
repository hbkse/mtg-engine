use crate::helpers::*;
use crate::ids::BAFFLING_END;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Baffling End: When this enchantment enters, exile target creature an opponent controls with mana value 3 or less.
// When this enchantment leaves the battlefield, target opponent creates a 3/3 green Dinosaur creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BAFFLING_END, "Baffling End", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature().max_mana_value(3))],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, exile target creature an opponent controls with mana value 3 or less."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![TargetSpec::opponent()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("rix", token_ids::DINOSAUR_3_3_GREEN_TRAMPLE),
                    Amount::Fixed(1),
                ),
            )
            .with_text("When this enchantment leaves the battlefield, target opponent creates a 3/3 green Dinosaur creature token with trample."),
        )
}
