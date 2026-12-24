use crate::helpers::*;
use crate::ids::VENTURE_FORTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Venture Forth: Exile cards from the top of your library until you exile a land card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. Exile Venture Forth with three time counters on it.
// Suspend 3—{1}{G}
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    let land = || ObjectFilter::card_in_exile().with_type(CardType::Land);
    CardDefinition::sorcery(VENTURE_FORTH, "Venture Forth", "{3}{G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(land()),
                    with_source: false,
                }
                .named("exiled"),
                Effect::put_onto_battlefield(Objects::Matching(exiled().with_type(CardType::Land))),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled().not_type(CardType::Land)),
                    position: LibraryPosition::BottomInRandomOrder,
                },
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{1}{G}")
}
