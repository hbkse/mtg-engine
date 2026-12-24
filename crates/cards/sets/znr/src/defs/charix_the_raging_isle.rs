use crate::helpers::*;
use crate::ids::CHARIX_THE_RAGING_ISLE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Charix, the Raging Isle: Spells your opponents cast that target Charix cost {2} more to cast.
// {3}: Charix gets +X/-X until end of turn, where X is the number of Islands you control.
pub fn card() -> CardDefinition {
    let islands = || count(ObjectFilter::permanent().subtype("Island").you_control());
    CardDefinition::creature(
        CHARIX_THE_RAGING_ISLE,
        "Charix, the Raging Isle",
        "{2}{U}{U}",
        &["Leviathan", "Crab"],
        0,
        17,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore {
        casters: Who::Opponent,
        amount: 2,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: islands(),
                toughness: Amount::Scaled(Box::new(islands()), -1),
            },
        )
        .with_text("{3}: Charix gets +X/-X until end of turn, where X is the number of Islands you control."),
    )
}
