use crate::ids::JACE_ARCHITECT_OF_THOUGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Jace, Architect of Thought: +1: Until your next turn, whenever a creature an opponent controls attacks, it gets -1/-0 until end of turn.
// −2: Reveal the top three cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other on the bottom of your library in any order.
// −8: For each player, search that player's library for a nonland card and exile it, then that player shuffles. You may cast those cards without paying their mana costs.
pub fn card() -> CardDefinition {
    // "Those cards": every card exiled by the searches so far (rule 608.2c).
    let exiled_so_far = Objects::Matching(ObjectFilter::card_in_exile().any_of(vec![
        ObjectFilter::card_in_exile().among(Objects::named("exiled")),
        ObjectFilter::card_in_exile().among(Objects::named("taken")),
    ]));
    CardDefinition::planeswalker(
        JACE_ARCHITECT_OF_THOUGHT,
        "Jace, Architect of Thought",
        "{2}{U}{U}",
        "Jace",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rule 603.7b: a delayed triggered ability with a stated
            // duration.
            Effect::Delayed {
                at: DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::attacks(
                    ObjectFilter::creature().opponent_controls(),
                ))),
                effect: Box::new(Effect::pump(Objects::Triggering, -1, 0)),
                targets: vec![],
                this_turn: false,
            },
        )
        .with_text("+1: Until your next turn, whenever a creature an opponent controls attacks, it gets -1/-0 until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            // Rules 700.3 / 608.2d: an opponent separates the revealed
            // cards; you choose the pile for your hand, the other goes to
            // the bottom in the order you choose (401.4).
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::separate_piles(
                    CardSource::TopOfLibrary(3),
                    PlayerRef::Controller,
                    CardDestination::Hand,
                    CardDestination::BottomOfLibraryAnyOrder,
                )),
            },
        )
        .with_text("−2: Reveal the top three cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                // Rules 701.23a / 701.23b: a search of each library in turn
                // (it may find nothing), then that player shuffles.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::LibraryOf(PlayerRef::ThatPlayer),
                            filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Exile,
                            rest: RestDestination::ShuffleLibrary,
                            together: vec![],
                        }.named("taken"),
                        Effect::call("exiled", exiled_so_far),
                    ])),
                },
                // Rule 608.2g: cast while the ability resolves, one at a
                // time, without paying their mana costs.
                Effect::cast_any_number(Objects::named("exiled"), true),
            ]),
        )
        .with_text("−8: For each player, search that player's library for a nonland card and exile it, then that player shuffles. You may cast those cards without paying their mana costs."),
    )
}
