use crate::helpers::*;
use crate::ids::MNEMONIC_WALL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mnemonic Wall: Defender
// When this creature enters, you may return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MNEMONIC_WALL, "Mnemonic Wall", "{4}{U}", &["Wall"], 0, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return target instant or sorcery card from your graveyard to your hand."),
        )
}
