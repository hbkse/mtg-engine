use crate::helpers::*;
use crate::ids::DISORIENTING_CHOICE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Disorienting Choice: For each opponent, choose up to one target artifact or enchantment that player controls. For each permanent chosen this way, its controller may exile it. Then if one or more of the chosen permanents are still on the battlefield, you search your library for up to that many land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISORIENTING_CHOICE, "Disorienting Choice", "{3}{G}").spell(
        vec![
            TargetSpec::object(artifact_or_enchantment())
                .opponent_controls()
                .optional(),
        ],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::exile(Objects::Target(0))),
                }),
            },
            // One opponent, so at most one permanent and one land card.
            Effect::when(
                one_exists(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            ),
        ]),
    )
}
