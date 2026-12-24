use crate::helpers::*;
use crate::ids::HEROES_FOR_HIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Heroes for Hire: When this enchantment enters, create three Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// Sacrifice a Treasure: Exile the top card of your library. You may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEROES_FOR_HIRE, "Heroes for Hire", "{3}{R}{R}")
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("msc", token_ids::TREASURE), 3))
            .with_text("When this enchantment enters, create three Treasure tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Treasure").you_control(),
            )],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Sacrifice a Treasure: Exile the top card of your library. You may play it this turn."),
    )
}
