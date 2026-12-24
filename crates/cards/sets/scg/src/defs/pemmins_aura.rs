use crate::helpers::*;
use crate::ids::PEMMINS_AURA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pemmin's Aura: Enchant creature
// {U}: Untap enchanted creature.
// {U}: Enchanted creature gains flying until end of turn.
// {U}: Enchanted creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
// {1}: Enchanted creature gets +1/-1 or -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PEMMINS_AURA,
        "Pemmin's Aura",
        "{1}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::Untap(Objects::Attached))
            .with_text("{U}: Untap enchanted creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::Attached, Keyword::Flying),
        )
        .with_text("{U}: Enchanted creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::Attached, Keyword::Shroud),
        )
        .with_text("{U}: Enchanted creature gains shroud until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::ChoiceOf(vec![
                Effect::pump(Objects::Attached, 1, -1),
                Effect::pump(Objects::Attached, -1, 1),
            ]),
        )
        .with_text("{1}: Enchanted creature gets +1/-1 or -1/+1 until end of turn."),
    )
}
