use crate::helpers::*;
use crate::ids::BANISH_FROM_EDORAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Banish from Edoras: This spell costs {2} less to cast if it targets a tapped creature.
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BANISH_FROM_EDORAS, "Banish from Edoras", "{4}{W}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
