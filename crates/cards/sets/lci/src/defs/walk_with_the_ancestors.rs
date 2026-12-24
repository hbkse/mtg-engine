use crate::helpers::*;
use crate::ids::WALK_WITH_THE_ANCESTORS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Walk with the Ancestors: Return up to one target permanent card from your graveyard to your hand. Discover 4. (Exile cards from the top of your library until you exile a nonland card with mana value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WALK_WITH_THE_ANCESTORS, "Walk with the Ancestors", "{4}{G}").spell(
        vec![TargetSpec::object(permanent_card(FilterZone::Graveyard).you_control()).optional()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::discover(PlayerRef::Controller, Amount::Fixed(4)),
        ]),
    )
}
