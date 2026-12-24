use crate::helpers::*;
use crate::ids::DAWNRAY_ARCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dawnray Archer: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {W}, {T}: This creature deals 1 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNRAY_ARCHER,
        "Dawnray Archer",
        "{2}{U}",
        &["Human", "Archer"],
        1,
        1,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().attacking(),
                ObjectFilter::creature().is_blocking(),
            ]))],
            Effect::damage(1, 0),
        )
        .with_text(
            "{W}, {T}: This creature deals 1 damage to target attacking or blocking creature.",
        ),
    )
}
