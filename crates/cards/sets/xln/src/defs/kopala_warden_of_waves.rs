use crate::ids::KOPALA_WARDEN_OF_WAVES;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Kopala, Warden of Waves: Spells your opponents cast that target a Merfolk you control cost {2} more to cast.
// Abilities your opponents activate that target a Merfolk you control cost {2} more to activate.
pub fn card() -> CardDefinition {
    let merfolk = ObjectFilter::permanent().subtype("Merfolk").you_control();
    CardDefinition::creature(
        KOPALA_WARDEN_OF_WAVES,
        "Kopala, Warden of Waves",
        "{1}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .legendary()
    // Rule 601.2f: judged with the spell's chosen targets; once per spell.
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .controlled_by(ControllerFilter::Opponent)
            .targeting(merfolk.clone()),
        amount: 2,
    }))
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_increase(ObjectFilter::in_zone(FilterZone::Any), "{2}")
            .activated_by(Who::Opponent)
            .that_target(merfolk),
    ))
}
