use crate::helpers::*;
use crate::ids::IZZET_GUILDMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Izzet Guildmage: ({U/R} can be paid with either {U} or {R}.)
// {2}{U}: Copy target instant spell you control with mana value 2 or less. You may choose new targets for the copy.
// {2}{R}: Copy target sorcery spell you control with mana value 2 or less. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    let small = |kind: CardType| {
        TargetSpec::object(
            ObjectFilter::spell()
                .with_type(kind)
                .you_control()
                .max_mana_value(2),
        )
    };
    CardDefinition::creature(
        IZZET_GUILDMAGE,
        "Izzet Guildmage",
        "{U/R}{U/R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![small(CardType::Instant)],
            Effect::copy_spell(0),
        )
        .with_text("{2}{U}: Copy target instant spell you control with mana value 2 or less. You may choose new targets for the copy."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![small(CardType::Sorcery)],
            Effect::copy_spell(0),
        )
        .with_text("{2}{R}: Copy target sorcery spell you control with mana value 2 or less. You may choose new targets for the copy."),
    )
}
