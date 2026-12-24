use crate::helpers::*;
use crate::ids::TRUMPETING_CARNOSAUR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Trumpeting Carnosaur: Trample
// When this creature enters, discover 5. (Exile cards from the top of your library until you exile a nonland card with mana value 5 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// {2}{R}, Discard this card: It deals 3 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUMPETING_CARNOSAUR,
        "Trumpeting Carnosaur",
        "{4}{R}{R}",
        &["Dinosaur"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::discover(PlayerRef::Controller, Amount::Fixed(5)))
            .with_text("When this creature enters, discover 5."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::DiscardThis],
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::damage(3, 0),
        )
        .with_text(
            "{2}{R}, Discard this card: It deals 3 damage to target creature or planeswalker.",
        ),
    )
}
