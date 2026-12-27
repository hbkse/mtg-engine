use crate::ids::WHIRLPOOL_WHELM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Whirlpool Whelm: Clash with an opponent, then return target creature to its owner's hand. If you win, you may put that creature on top of its owner's library instead. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHIRLPOOL_WHELM, "Whirlpool Whelm", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::clash(),
            // "You may put that creature on top of its owner's library
            // instead": with a won clash, a choice between the two.
            Effect::if_else(
                Condition::won_clash(),
                Effect::ChoiceOf(vec![
                    Effect::ReturnToHand(Objects::Target(0))
                        .worded("Return it to its owner's hand"),
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    }
                    .worded("Put it on top of its owner's library"),
                ]),
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        ]),
    )
}
