use crate::helpers::*;
use crate::ids::ISILDURS_FATEFUL_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Isildur's Fateful Strike: (You may cast a legendary instant only if you control a legendary creature or planeswalker.)
// Destroy target creature. If its controller has more than four cards in hand, they exile cards from their hand equal to the difference.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().controlled_by_that_player());
    CardDefinition::instant(
        ISILDURS_FATEFUL_STRIKE,
        "Isildur's Fateful Strike",
        "{2}{B}{B}",
    )
    .legendary()
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: hand(),
                        n: 5,
                    },
                    // The player chooses the cards (rule 608.2d).
                    Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_hand().controlled_by_that_player(),
                        count: Amount::Minus(Box::new(hand()), Box::new(Amount::Fixed(4))),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    },
                )),
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
        ]),
    )
}
