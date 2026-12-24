use crate::helpers::*;
use crate::ids::SEAFLOOR_STALKER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};

// Seafloor Stalker: {4}{U}: This creature gets +1/+0 until end of turn and can't be blocked this turn. This ability costs {1} less to activate for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEAFLOOR_STALKER,
        "Seafloor Stalker",
        "{2}{U}",
        &["Merfolk", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(party_size()),
            ..ActivatedAbility::new(
                vec![mana("{4}{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 0),
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                ]),
            )
        })
        .with_text("{4}{U}: This creature gets +1/+0 until end of turn and can't be blocked this turn. This ability costs {1} less to activate for each creature in your party."),
    )
}
