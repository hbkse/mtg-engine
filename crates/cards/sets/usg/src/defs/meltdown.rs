use crate::ids::MELTDOWN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Meltdown: Destroy each artifact with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MELTDOWN, "Meltdown", "{X}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .max_mana_value_amount(Amount::X),
        )),
    )
}
