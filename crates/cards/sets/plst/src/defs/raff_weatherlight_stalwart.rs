use crate::helpers::*;
use crate::ids::RAFF_WEATHERLIGHT_STALWART;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Raff, Weatherlight Stalwart: Whenever you cast an instant or sorcery spell, you may tap two untapped creatures you control. If you do, draw a card.
// {3}{W}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAFF_WEATHERLIGHT_STALWART,
        "Raff, Weatherlight Stalwart",
        "{W}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::if_you_tap(
                mtg_engine_core::target::ObjectFilter::creature(),
                2,
                Effect::draw(1),
            ),
        )
        .with_text("Whenever you cast an instant or sorcery spell, you may tap two untapped creatures you control. If you do, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{W}")],
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Vigilance,
                ),
            ]),
        )
        .with_text("{3}{W}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn."),
    )
}
