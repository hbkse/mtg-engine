use crate::ids::COVENANT_OF_MINDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Covenant of Minds: Reveal the top three cards of your library. Target opponent may choose to put those cards into your hand. If they don't, put those cards into your graveyard and draw five cards.
pub fn card() -> CardDefinition {
    let top_three = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(3)),
    };
    CardDefinition::sorcery(COVENANT_OF_MINDS, "Covenant of Minds", "{4}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Reveal(top_three()),
            // Rule 608.2d: the opponent makes the choice as it resolves.
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::ReturnToHand(top_three()).worded("Put those cards into that player's hand"),
                    Effect::seq(vec![Effect::PutIntoGraveyard(top_three()), Effect::draw(5)]).worded("Put those cards into that player's graveyard, and that player draws five cards"),
                ])),
            },
        ]),
    )
}
