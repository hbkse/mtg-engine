use crate::helpers::*;
use crate::ids::SACELLUM_ARCHERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sacellum Archers: {R}{W}, {T}: This creature deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SACELLUM_ARCHERS,
        "Sacellum Archers",
        "{2}{G}",
        &["Elf", "Archer"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().attacking(),
                ObjectFilter::creature().is_blocking(),
            ]))],
            Effect::damage(2, 0),
        )
        .with_text(
            "{R}{W}, {T}: This creature deals 2 damage to target attacking or blocking creature.",
        ),
    )
}
