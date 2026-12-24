use crate::helpers::*;
use crate::ids::GRANULATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Granulate: Destroy each nonland artifact with mana value 4 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRANULATE, "Granulate", "{2}{R}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            artifact().not_type(CardType::Land).max_mana_value(4),
        )),
    )
}
