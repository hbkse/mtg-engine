use crate::helpers::*;
use crate::ids::AMINATOU_THE_FATESHIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aminatou, the Fateshifter: +1: Draw a card, then put a card from your hand on top of your library.
// −1: Exile another target permanent you own, then return it to the battlefield under your control.
// −6: Choose left or right. Each player gains control of all nonland permanents other than Aminatou controlled by the next player in the chosen direction.
// Aminatou, the Fateshifter can be your commander.
pub fn card() -> CardDefinition {
    // Which deck it may command (rule 903.3) is no part of a game.

    let others = || ObjectFilter::permanent().not_type(CardType::Land).other();
    CardDefinition::planeswalker(AMINATOU_THE_FATESHIFTER, "Aminatou, the Fateshifter", "{W}{U}{B}", "Aminatou", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(1, vec![], Effect::seq(vec![
                Effect::draw(1),
                Effect::choose_objects(PlayerRef::Controller, ObjectFilter::card_in_hand().you_control(), 1)
                    .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::Top,
                },
            ]))
            .with_text("+1: Draw a card, then put a card from your hand on top of your library."),
        )
        .with_ability(
            Ability::loyalty(-1, vec![TargetSpec::object(ObjectFilter::permanent().you_own().other())], Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // The object it became in exile (400.7j); a token stays there
                // (111.8).
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]))
            .with_text("−1: Exile another target permanent you own, then return it to the battlefield under your control."),
        )
        .with_ability(
            // With two players the next player is the other one in either
            // direction (the ruling), so left or right isn't asked. Both sets
            // are fixed before either changes hands (608.2h).
            Ability::loyalty(-6, vec![], Effect::seq(vec![
                Effect::call("yours", Objects::Matching(others().you_control())),
                Effect::call("theirs", Objects::Matching(others().opponent_controls())),
                Effect::GainControl {
                    what: Objects::named("theirs"),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::GainControl {
                    what: Objects::named("yours"),
                    player: PlayerRef::EachOpponent,
                    until_end_of_turn: false,
                },
            ]))
            .with_text("−6: Choose left or right. Each player gains control of all nonland permanents other than Aminatou controlled by the next player in the chosen direction."),
        )
}
