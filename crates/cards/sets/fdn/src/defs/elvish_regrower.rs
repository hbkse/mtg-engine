use crate::ids::ELVISH_REGROWER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elvish Regrower: When this creature enters, return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_REGROWER,
        "Elvish Regrower",
        "{2}{G}{G}",
        &["Elf", "Druid"],
        4,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_control().any_type(&[
                Creature,
                Artifact,
                Enchantment,
                Land,
                Planeswalker,
            ]),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    ).with_text("When this creature enters, return target permanent card from your graveyard to your hand."))
}
