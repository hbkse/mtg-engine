use crate::helpers::*;
use crate::ids::SADISTIC_OBSESSION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Sadistic Obsession: Enchant creature
// Enchanted creature has "{B}, {T}: Put a -1/-1 counter on target creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SADISTIC_OBSESSION,
        "Sadistic Obsession",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{B}"), Cost::Tap],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            )
            .with_text("{B}, {T}: Put a -1/-1 counter on target creature."),
        ),
    }))
}
