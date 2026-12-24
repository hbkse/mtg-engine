use crate::ids::PSYCHOTIC_EPISODE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Psychotic Episode: Target player reveals their hand and the top card of their library. You choose a card revealed this way. That player puts the chosen card on the bottom of their library.
// Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHOTIC_EPISODE, "Psychotic Episode", "{1}{B}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rule 701.20a: shown to everyone, whoever is targeted.
                Effect::Reveal(Objects::Matching(
                    ObjectFilter::card_in_hand().controlled_by(ControllerFilter::TargetPlayer(0)),
                )),
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::HandOf(PlayerRef::Target(0)),
                        CardSource::TopOfLibraryOf {
                            of: PlayerRef::Target(0),
                            count: 1,
                        },
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any),
                    min: 1,
                    max: 1,
                    destination: CardDestination::BottomOfLibraryAnyOrder,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_ability(Ability::madness("{1}{B}"))
}
