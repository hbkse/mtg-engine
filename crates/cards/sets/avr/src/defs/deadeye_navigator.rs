use crate::helpers::*;
use crate::ids::DEADEYE_NAVIGATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Deadeye Navigator: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Deadeye Navigator is paired with another creature, each of those creatures has "{1}{U}: Exile this creature, then return it to the battlefield under your control."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_NAVIGATOR,
        "Deadeye Navigator",
        "{4}{U}{U}",
        &["Spirit"],
        5,
        5,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                // "Return it": the card it became in exile (400.7j).
                Effect::put_onto_battlefield(Objects::named("exiled")),
            ]),
        )
        .with_text(
            "{1}{U}: Exile this creature, then return it to the battlefield under your control.",
        ),
    ))
}
