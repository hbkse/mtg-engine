use crate::helpers::*;
use crate::ids::VIGILANT_MARTYR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vigilant Martyr: Sacrifice this creature: Regenerate target creature.
// {W}{W}, {T}, Sacrifice this creature: Counter target spell that targets an enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIGILANT_MARTYR,
        "Vigilant Martyr",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Regenerate target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::spell().targeting(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            ))],
            Effect::counter(0),
        )
        .with_text("{W}{W}, {T}, Sacrifice this creature: Counter target spell that targets an enchantment."),
    )
}
