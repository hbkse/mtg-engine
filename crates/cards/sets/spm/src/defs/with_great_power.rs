use crate::ids::WITH_GREAT_POWER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// With Great Power . . .: Enchant creature you control
// Enchanted creature gets +2/+2 for each Aura and Equipment attached to it.
// All damage that would be dealt to you is dealt to enchanted creature instead.
pub fn card() -> CardDefinition {
    let attached = Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .subtype("Equipment")
                    .attached_to_same_object(),
            ),
            what: Aggregate::Count,
        }),
        2,
    );
    CardDefinition::aura(
        WITH_GREAT_POWER,
        "With Great Power . . .",
        "{3}{W}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: attached.clone(),
        toughness: attached,
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::RedirectTo(ObjectFilter::attached()),
    }))
}
