use crate::ids::CLEANFALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Enchantment;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Cleanfall: Destroy all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEANFALL, "Cleanfall", "{2}{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(Enchantment),
            )),
        )
}
