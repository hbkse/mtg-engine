use crate::helpers::*;
use crate::ids::ASININE_ANTICS;
use crate::token_ids::CURSED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Asinine Antics: You may cast this spell as though it had flash if you pay {2} more to cast it.
// For each creature your opponents control, create a Cursed Role token attached to that creature. (If you control another Role on it, put that one into the graveyard. Enchanted creature is 1/1.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASININE_ANTICS, "Asinine Antics", "{2}{U}{U}")
        .with_ability(Ability::FlashIfPaying(cost("{2}")))
        .spell(
            vec![],
            // Rule 111.1: one token per creature, all created at once.
            create_role(
                CURSED,
                Objects::Matching(ObjectFilter::creature().opponent_controls()),
            ),
        )
}
