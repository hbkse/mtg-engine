use crate::helpers::*;
use crate::ids::SUNSET_STRIKEMASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunset Strikemaster: {T}: Add {R}.
// {2}{R}, {T}, Sacrifice this creature: It deals 6 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSET_STRIKEMASTER,
        "Sunset Strikemaster",
        "{1}{R}",
        &["Human", "Monk"],
        3,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Red))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(mtg_engine_core::ability::Keyword::Flying),
            )],
            Effect::damage(6, 0),
        )
        .with_text("{2}{R}, {T}, Sacrifice this creature: It deals 6 damage to target creature with flying."),
    )
}
