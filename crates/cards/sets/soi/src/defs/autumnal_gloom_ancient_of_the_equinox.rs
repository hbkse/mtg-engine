use crate::helpers::*;
use crate::ids::AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::turn::Step;

// Autumnal Gloom: {B}: Mill a card.
// Delirium — At the beginning of your end step, if there are four or more card types among cards in your graveyard, transform this enchantment.
// // Ancient of the Equinox: Trample, hexproof
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX,
        "Autumnal Gloom",
        "{2}{G}",
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{B}: Mill a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            delirium(),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Delirium — At the beginning of your end step, if there are four or more card types among cards in your graveyard, transform this enchantment."),
    )
    .with_back_face(
        CardDefinition::creature(
            AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX,
            "Ancient of the Equinox",
            "",
            &["Treefolk"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Trample, Keyword::Hexproof]),
    )
}
