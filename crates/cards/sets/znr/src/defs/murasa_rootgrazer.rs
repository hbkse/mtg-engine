use crate::ids::MURASA_ROOTGRAZER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Murasa Rootgrazer: Vigilance
// {T}: You may put a basic land card from your hand onto the battlefield.
// {T}: Return target basic land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURASA_ROOTGRAZER,
        "Murasa Rootgrazer",
        "{G}{W}",
        &["Beast"],
        2,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{T}: You may put a basic land card from your hand onto the battlefield."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{T}: Return target basic land you control to its owner's hand."),
    )
}
