use crate::helpers::*;
use crate::ids::INVASION_OF_SHANDALAR_LEYLINE_SURGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Invasion of Shandalar: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, return up to three target permanent cards from your graveyard to your hand.
// // Leyline Surge: At the beginning of your upkeep, you may put a permanent card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_SHANDALAR_LEYLINE_SURGE,
        "Invasion of Shandalar",
        "{3}{G}{G}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(permanent_card(FilterZone::Graveyard).you_own())
                .up_to(Amount::Fixed(3))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("When this Siege enters, return up to three target permanent cards from your graveyard to your hand."),
    )
    .with_back_face(
        CardDefinition::enchantment(INVASION_OF_SHANDALAR_LEYLINE_SURGE, "Leyline Surge", "")
            .with_color_indicator(&[Color::Green])
            .with_ability(
                Ability::triggered(
                    Trigger::your_upkeep(),
                    vec![],
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: permanent_card(FilterZone::Hand).you_own(),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                )
                .with_text("At the beginning of your upkeep, you may put a permanent card from your hand onto the battlefield."),
            ),
    )
}
