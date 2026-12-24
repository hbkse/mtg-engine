use crate::ids::DOLMEN_GATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dolmen Gate: Prevent all combat damage that would be dealt to attacking creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DOLMEN_GATE, "Dolmen Gate", "{2}").with_ability(Ability::Static(
        StaticAbility::Prevent {
            combat: Some(true),
            to: Some(ObjectFilter::creature().attacking().you_control()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: None,
        },
    ))
}
