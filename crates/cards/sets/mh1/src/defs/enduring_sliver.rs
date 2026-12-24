use crate::helpers::*;
use crate::ids::ENDURING_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Enduring Sliver: Outlast {2} ({2}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Other Sliver creatures you control have outlast {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_SLIVER,
        "Enduring Sliver",
        "{1}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::outlast("{2}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Sliver").other(),
        ability: Box::new(Ability::outlast("{2}")),
    }))
}
