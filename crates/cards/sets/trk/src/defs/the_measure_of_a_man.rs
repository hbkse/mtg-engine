use crate::helpers::*;
use crate::ids::THE_MEASURE_OF_A_MAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Measure of a Man: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile up to one target nontoken artifact or creature.
// II — Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// III — Return the exiled card to the battlefield under its owner's control. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_MEASURE_OF_A_MAN, "The Measure of a Man", "{2}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(artifact_or_creature().token(false)).optional()],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("I — Exile up to one target nontoken artifact or creature."),
        )
        .with_ability(
            Ability::chapter(&[2], vec![], Effect::investigate()).with_text(
                "II — Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
            ),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::ExiledWithThis,
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::gain_life(2),
                ]),
            )
            .with_text("III — Return the exiled card to the battlefield under its owner's control. You gain 2 life."),
        )
}
