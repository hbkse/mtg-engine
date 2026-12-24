use crate::helpers::*;
use crate::ids::ELVISH_HEXHUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Hexhunter: {G/W}, {T}, Sacrifice this creature: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_HEXHUNTER,
        "Elvish Hexhunter",
        "{G/W}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G/W}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{G/W}, {T}, Sacrifice this creature: Destroy target enchantment."),
    )
}
