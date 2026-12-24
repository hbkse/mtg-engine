use crate::helpers::*;
use crate::ids::THOUGHT_HEMORRHAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thought Hemorrhage: Choose a nonland card name. Target player reveals their hand. Thought Hemorrhage deals 3 damage to that player for each card with the chosen name revealed this way. Search that player's graveyard, hand, and library for all cards with that name and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    let their = |filter: ObjectFilter| {
        filter
            .owned_by(ControllerFilter::TargetPlayer(0))
            .chosen_name()
    };
    CardDefinition::sorcery(THOUGHT_HEMORRHAGE, "Thought Hemorrhage", "{2}{B}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(Box::new(count(their(ObjectFilter::card_in_hand()))), 3),
            },
            Effect::exile(Objects::Matching(their(ObjectFilter::card_in_graveyard()))),
            // Rule 701.23b: finding cards in a hidden zone (hand included)
            // is optional; the graveyard above isn't.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: their(ObjectFilter::card_in_hand()),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ]),
    )
}
