use crate::helpers::*;
use crate::ids::KJELDORAN_PRIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kjeldoran Pride: Enchant creature
// Enchanted creature gets +1/+2.
// {2}{U}: Attach this Aura to target creature other than enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KJELDORAN_PRIDE,
        "Kjeldoran Pride",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().except(ObjectFilter::attached()),
            )],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
        .with_text("{2}{U}: Attach this Aura to target creature other than enchanted creature."),
    )
}
