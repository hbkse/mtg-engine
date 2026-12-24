use crate::helpers::*;
use crate::ids::WONDROUS_CRUCIBLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wondrous Crucible: Permanents you control have ward {2}.
// At the beginning of your end step, mill two cards, then exile a nonland card at random from your graveyard. Copy it. You may cast the copy without paying its mana cost. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WONDROUS_CRUCIBLE, "Wondrous Crucible", "{7}")
.with_ability(have(ObjectFilter::permanent().you_control(), Ability::ward("{2}", 0)))
.with_ability(Ability::triggered(
    Trigger::your_end_step(),
    vec![],
    Effect::seq(vec![
        Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(2) },
        Effect::ChooseAtRandom {
            among: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            filter: ObjectFilter::card_in_graveyard().not_type(CardType::Land),
            count: 1,
        }.named("chosen"),
        Effect::exile(Objects::named("chosen")).named("exiled"),
        Effect::cast_copy_of(Objects::named("exiled"), true),
    ]),
).with_text("At the beginning of your end step, mill two cards, then exile a nonland card at random from your graveyard. Copy it. You may cast the copy without paying its mana cost. (A copy of a permanent spell becomes a token.)"))
}
