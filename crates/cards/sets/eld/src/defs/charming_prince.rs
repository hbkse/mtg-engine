use crate::helpers::*;
use crate::ids::CHARMING_PRINCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Charming Prince: When this creature enters, choose one — Scry 2; or you gain 3 life; or exile another target creature you own. Return it to the battlefield under your control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARMING_PRINCE,
        "Charming Prince",
        "{1}{W}",
        &["Human", "Noble"],
        2,
        2,
    )
    .with_ability(Ability::triggered_modal(
        Trigger::this_enters(),
        None,
        vec![
            (vec![], Effect::scry(2)),
            (vec![], Effect::gain_life(3)),
            (
                vec![TargetSpec::creature().you_control().other()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                ]),
            ),
        ],
        false,
    ).with_text("When this creature enters, choose one —\n• Scry 2.\n• You gain 3 life.\n• Exile another target creature you own. Return it to the battlefield under your control at the beginning of the next end step."))
}
