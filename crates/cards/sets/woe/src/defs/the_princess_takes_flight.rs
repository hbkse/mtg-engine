use crate::ids::THE_PRINCESS_TAKES_FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Princess Takes Flight: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile up to one target creature.
// II — Target creature you control gets +2/+2 and gains flying until end of turn.
// III — Return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_PRINCESS_TAKES_FLIGHT,
        "The Princess Takes Flight",
        "{2}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::creature().optional()],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("I — Exile up to one target creature."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Flying),
            ]),
        )
        .with_text(
            "II — Target creature you control gets +2/+2 and gains flying until end of turn.",
        ),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("III — Return the exiled card to the battlefield under its owner's control."),
    )
}
