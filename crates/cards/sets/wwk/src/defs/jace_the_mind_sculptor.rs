use crate::ids::JACE_THE_MIND_SCULPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jace, the Mind Sculptor: +2: Look at the top card of target player's library. You may put that card on the bottom of that player's library.
// 0: Draw three cards, then put two cards from your hand on top of your library in any order.
// −1: Return target creature to its owner's hand.
// −12: Exile all cards from target player's library, then that player shuffles their hand into their library.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(JACE_THE_MIND_SCULPTOR, "Jace, the Mind Sculptor", "{2}{U}{U}", "Jace", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![TargetSpec::player()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Target(0),
                        count: 1,
                    },
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BottomOfLibraryAnyOrder,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("+2: Look at the top card of target player's library. You may put that card on the bottom of that player's library."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    Effect::draw(3),
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand().you_control(),
                        count: Amount::Fixed(2),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::PutIntoLibrary {
                        what: Objects::named("chosen"),
                        position: LibraryPosition::TopInAnyOrder,
                    },
                ]),
            )
            .with_text("0: Draw three cards, then put two cards from your hand on top of your library in any order."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("−1: Return target creature to its owner's hand."),
        )
        .with_ability(
            Ability::loyalty(
                -12,
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_library().owned_by(ControllerFilter::TargetPlayer(0)),
                    )),
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(
                            ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                        ),
                        position: LibraryPosition::Shuffled,
                    },
                ]),
            )
            .with_text("−12: Exile all cards from target player's library, then that player shuffles their hand into their library."),
        )
}
