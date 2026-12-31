use crate::helpers::*;
use crate::ids::SEA_GATE_LOREMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sea Gate Loremaster: {T}: Draw a card for each Ally you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEA_GATE_LOREMASTER,
        "Sea Gate Loremaster",
        "{4}{U}",
        &["Merfolk", "Wizard", "Ally"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::permanent().you_control().subtype("Ally")),
            },
        )
        .with_text("{T}: Draw a card for each Ally you control."),
    )
}
