use crate::helpers::*;
use crate::ids::JACE_MULTIVERSE_ARCHITECT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Jace, Multiverse Architect: At the beginning of combat on each opponent's turn, they may pay {2}. If they don't, creatures they control can't attack Jaces you control this turn.
// +1: Draw two cards, then put a card from your hand on the bottom of your library.
// −3: Exile another target planeswalker or creature you control. Reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
// Jace, Multiverse Architect can be your commander.
pub fn card() -> CardDefinition {
    // "Can be your commander" (rule 903.3) is about building a Commander
    // deck: nothing here asks it.
    CardDefinition::planeswalker(
        JACE_MULTIVERSE_ARCHITECT,
        "Jace, Multiverse Architect",
        "{1}{W}{U}{B}{R}",
        "Jace",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Opponent),
            vec![],
            unless_paid(
                PlayerRef::Triggering,
                mana_to_pay("{2}"),
                // Rule 611.2c: creatures and Jaces that arrive later too.
                Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Restriction {
                        filter: ObjectFilter::creature().opponent_controls(),
                        restriction: Restriction::CantAttackPermanent(
                            ObjectFilter::permanent().subtype("Jace").you_control(),
                        ),
                    },
                ),
            ),
        )
        .with_text("At the beginning of combat on each opponent's turn, they may pay {2}. If they don't, creatures they control can't attack Jaces you control this turn."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().you_control(),
                    1,
                )
                .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::Bottom,
                },
            ]),
        )
        .with_text("+1: Draw two cards, then put a card from your hand on the bottom of your library."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature_or_planeswalker().you_control().other()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            ]),
        )
        .with_text("−3: Exile another target planeswalker or creature you control. Reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
    )
}
