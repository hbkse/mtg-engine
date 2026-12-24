use crate::helpers::*;
use crate::ids::KINDLY_STRANGER_DEMON_POSSESSED_WITCH;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Kindly Stranger: Delirium — {2}{B}: Transform this creature. Activate only if there are four or more card types among cards in your graveyard.
// // Demon-Possessed Witch: When this creature transforms into Demon-Possessed Witch, you may destroy target creature.
pub fn card() -> CardDefinition {
    let witch = CardDefinition::creature(
        KINDLY_STRANGER_DEMON_POSSESSED_WITCH,
        "Demon-Possessed Witch",
        "",
        &["Human", "Shaman"],
        4,
        3,
    )
    .with_color_indicator(&[Color::Black])
    .with_ability(
        Ability::triggered(
            Trigger::transforms_into_this(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature transforms into Demon-Possessed Witch, you may destroy target creature."),
    );
    CardDefinition::creature(
        KINDLY_STRANGER_DEMON_POSSESSED_WITCH,
        "Kindly Stranger",
        "{2}{B}",
        &["Human"],
        2,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(delirium()),
            ..ActivatedAbility::new(
                vec![mana("{2}{B}")],
                vec![],
                Effect::Transform(Objects::This),
            )
        })
        .with_text("Delirium — {2}{B}: Transform this creature. Activate only if there are four or more card types among cards in your graveyard."),
    )
    .with_back_face(witch)
}
