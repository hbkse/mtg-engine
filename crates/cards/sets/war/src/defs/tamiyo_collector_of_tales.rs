use crate::ids::TAMIYO_COLLECTOR_OF_TALES;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tamiyo, Collector of Tales: Spells and abilities your opponents control can't cause you to discard cards or sacrifice permanents.
// +1: Choose a nonland card name, then reveal the top four cards of your library. Put all cards with the chosen name from among them into your hand and the rest into your graveyard.
// −3: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TAMIYO_COLLECTOR_OF_TALES,
        "Tamiyo, Collector of Tales",
        "{2}{G}{U}",
        "Tamiyo",
        5,
    )
    .legendary()
    // Rule 101.2.
    .with_ability(Ability::Static(StaticAbility::opponents_cant_cause_you_to(true, true)))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().chosen_name(),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]),
        )
        .with_text("+1: Choose a nonland card name, then reveal the top four cards of your library. Put all cards with the chosen name from among them into your hand and the rest into your graveyard."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−3: Return target card from your graveyard to your hand."),
    )
}
