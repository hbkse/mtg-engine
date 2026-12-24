use crate::helpers::*;
use crate::ids::STASIS_CELL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stasis Cell: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// {3}{U}: Attach this Aura to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STASIS_CELL,
        "Stasis Cell",
        "{4}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::creature()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
        .with_text("{3}{U}: Attach this Aura to target creature."),
    )
}
