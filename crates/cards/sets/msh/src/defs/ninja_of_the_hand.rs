use crate::helpers::*;
use crate::ids::NINJA_OF_THE_HAND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Ninja of the Hand: Deathtouch
// Power-up — {4}{B}: Each opponent discards a card. Put a +1/+1 counter on this creature. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NINJA_OF_THE_HAND,
        "Ninja of the Hand",
        "{2}{B}",
        &["Human", "Ninja", "Villain"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::power_up(
            vec![mana("{4}{B}")],
            vec![],
            Effect::seq(vec![
                discard_for(1, PlayerRef::EachOpponent),
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("Power-up — {4}{B}: Each opponent discards a card. Put a +1/+1 counter on this creature."),
    )
}
