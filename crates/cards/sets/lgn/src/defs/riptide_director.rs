use crate::helpers::*;
use crate::ids::RIPTIDE_DIRECTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Riptide Director: {2}{U}{U}, {T}: Draw a card for each Wizard you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_DIRECTOR,
        "Riptide Director",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}"), Cost::Tap],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(of_type("Wizard").you_control()),
            },
        )
        .with_text("{2}{U}{U}, {T}: Draw a card for each Wizard you control."),
    )
}
