use crate::helpers::*;
use crate::ids::SPAWNBED_PROTECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spawnbed Protector: At the beginning of your end step, return up to one target Eldrazi creature card from your graveyard to your hand. Create two 1/1 colorless Eldrazi Scion creature tokens with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPAWNBED_PROTECTOR,
        "Spawnbed Protector",
        "{7}",
        &["Eldrazi"],
        6,
        8,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![
                TargetSpec::object(creature_card_in_your_graveyard().subtype("Eldrazi"))
                    .up_to(Amount::Fixed(1)),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::create_tokens(token("m3c", token_ids::ELDRAZI_SCION), 2),
            ]),
        )
        .with_text("At the beginning of your end step, return up to one target Eldrazi creature card from your graveyard to your hand. Create two 1/1 colorless Eldrazi Scion creature tokens with \"Sacrifice this token: Add {C}.\""),
    )
}
