use crate::helpers::*;
use crate::ids::LIVING_LIGHTNING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Living Lightning: When this creature dies, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIVING_LIGHTNING, "Living Lightning", "{3}{R}", &["Elemental", "Shaman"], 3, 2).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature dies, return target instant or sorcery card from your graveyard to your hand."),
    )
}
