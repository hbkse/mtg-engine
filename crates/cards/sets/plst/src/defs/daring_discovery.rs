use crate::ids::DARING_DISCOVERY;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Daring Discovery: Up to three target creatures can't block this turn.
// Discover 4. (Exile cards from the top of your library until you exile a nonland card with mana value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARING_DISCOVERY, "Daring Discovery", "{4}{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
            Effect::discover(PlayerRef::Controller, Amount::Fixed(4)),
        ]),
    )
}
