use crate::helpers::*;
use crate::ids::ETALIS_FAVOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Etali's Favor: Enchant creature you control
// When this Aura enters, discover 3. (Exile cards from the top of your library until you exile a nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// Enchanted creature gets +1/+1 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ETALIS_FAVOR,
        "Etali's Favor",
        "{2}{R}",
        creatures_you_control(),
    )
    .with_ability(
        Ability::when_enters(Effect::discover(PlayerRef::Controller, Amount::Fixed(3)))
            .with_text("When this Aura enters, discover 3."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
