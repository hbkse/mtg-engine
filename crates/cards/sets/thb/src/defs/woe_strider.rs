use crate::helpers::*;
use crate::ids::WOE_STRIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;

// Woe Strider: When this creature enters, create a 0/1 white Goat creature token.
// Sacrifice another creature: Scry 1.
// Escape—{3}{B}{B}, Exile four other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOE_STRIDER, "Woe Strider", "{2}{B}", &["Horror"], 3, 2)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("thb", token_ids::GOAT), 1))
                .with_text("When this creature enters, create a 0/1 white Goat creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control().other())],
                vec![],
                Effect::Scry(Amount::Fixed(1)),
            )
            .with_text("Sacrifice another creature: Scry 1."),
        )
        .with_ability(Ability::escape("{3}{B}{B}", 4))
        .with_ability(Ability::escapes_with_counters(
            CounterKind::PlusOnePlusOne,
            2,
        ))
}
