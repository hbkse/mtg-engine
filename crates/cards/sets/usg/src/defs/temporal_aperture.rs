use crate::helpers::*;
use crate::ids::TEMPORAL_APERTURE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Temporal Aperture: {5}, {T}: Shuffle your library, then reveal the top card. Until end of turn, for as long as that card remains on top of your library, play with the top card of your library revealed and you may play that card without paying its mana cost. (If it has X in its mana cost, X is 0.)
pub fn card() -> CardDefinition {
    let top = || ObjectFilter::card_in_library().top_of_library().you_own();
    CardDefinition::artifact(TEMPORAL_APERTURE, "Temporal Aperture", "{2}")
.with_ability(Ability::activated(vec![mana("{5}"), Cost::Tap], vec![], Effect::seq(vec![Effect::Shuffle { player: PlayerRef::Controller }, Effect::Reveal(Objects::Matching(top())).named("revealed"), Effect::ForAsLongAs { condition: ForAsLongAs::MatchesThisTurn { what: Objects::named("revealed"), filter: top() }, effect: Box::new(Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::PlayWithTopCardRevealed), Ability::Static(StaticAbility::may_play_free(top()))])) }])).with_text("{5}, {T}: Shuffle your library, then reveal the top card. Until end of turn, for as long as that card remains on top of your library, play with the top card of your library revealed and you may play that card without paying its mana cost."))
}
