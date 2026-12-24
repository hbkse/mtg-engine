use crate::helpers::*;
use crate::ids::VELA_THE_NIGHT_CLAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Vela the Night-Clad: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Other creatures you control have intimidate.
// Whenever Vela or another creature you control leaves the battlefield, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VELA_THE_NIGHT_CLAD,
        "Vela the Night-Clad",
        "{4}{U}{B}",
        &["Human", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Intimidate,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature(),
            ])),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever Vela or another creature you control leaves the battlefield, each opponent loses 1 life."),
    )
}
