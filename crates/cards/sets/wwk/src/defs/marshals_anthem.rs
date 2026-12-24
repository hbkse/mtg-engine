use crate::helpers::*;
use crate::ids::MARSHALS_ANTHEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Marshal's Anthem: Multikicker {1}{W} (You may pay an additional {1}{W} any number of times as you cast this spell.)
// Creatures you control get +1/+1.
// When this enchantment enters, return up to X target creature cards from your graveyard to the battlefield, where X is the number of times this enchantment was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARSHALS_ANTHEM, "Marshal's Anthem", "{2}{W}{W}")
        .with_ability(Ability::multikicker("{1}{W}"))
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(times_kicked())],
                Effect::put_onto_battlefield(Objects::EachTarget),
            )
            .with_text("When this enchantment enters, return up to X target creature cards from your graveyard to the battlefield, where X is the number of times this enchantment was kicked."),
        )
}
