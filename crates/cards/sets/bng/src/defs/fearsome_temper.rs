use crate::helpers::*;
use crate::ids::FEARSOME_TEMPER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fearsome Temper: Enchant creature
// Enchanted creature gets +2/+2 and has "{2}{R}: Target creature can't block this creature this turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FEARSOME_TEMPER,
        "Fearsome Temper",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{2}{R}")],
                vec![TargetSpec::creature()],
                Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
                ),
            )
            .with_text("{2}{R}: Target creature can't block this creature this turn."),
        ),
    }))
}
