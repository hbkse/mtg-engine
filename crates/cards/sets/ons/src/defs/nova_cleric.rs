use crate::helpers::*;
use crate::ids::NOVA_CLERIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nova Cleric: {2}{W}, {T}, Sacrifice this creature: Destroy all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVA_CLERIC,
        "Nova Cleric",
        "{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )),
        )
        .with_text("{2}{W}, {T}, Sacrifice this creature: Destroy all enchantments."),
    )
}
