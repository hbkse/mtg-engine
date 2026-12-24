use crate::helpers::*;
use crate::ids::ARTHUR_MARIGOLD_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Arthur, Marigold Knight: Haste
// Whenever Arthur and at least one other creature attack, look at the top six cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking. Put the rest on the bottom of your library in a random order. Return that creature to its owner's hand at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARTHUR_MARIGOLD_KNIGHT,
        "Arthur, Marigold Knight",
        "{2}{U}{R}{W}",
        &["Mouse", "Knight"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            // As battalion: the other attackers are counted as it attacks.
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: one_exists(ObjectFilter::creature().attacking().other()),
            },
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }
                .named("entered"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("entered"),
                        filter: ObjectFilter::permanent(),
                    },
                    Effect::seq(vec![
                        // Rule 508.4: it enters attacking; its controller
                        // chooses what.
                        Effect::PutIntoCombatAttacking(Objects::named("entered")),
                        // Rule 603.7c: "that creature".
                        Effect::delayed(
                            DelayedAt::EndOfCombat,
                            Effect::ReturnToHand(Objects::named("entered")),
                        ),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever Arthur and at least one other creature attack, look at the top six cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking. Put the rest on the bottom of your library in a random order. Return that creature to its owner's hand at end of combat."),
    )
}
