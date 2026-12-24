use crate::helpers::*;
use crate::ids::DIMENSIONAL_BREACH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Dimensional Breach: Exile all permanents. For as long as any of those cards remain exiled, at the beginning of each player's upkeep, that player returns one of the exiled cards they own to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIMENSIONAL_BREACH, "Dimensional Breach", "{5}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::permanent())).named("exiled"),
            Effect::delayed(
                DelayedAt::WheneverForRestOfGame(Box::new(Trigger::While {
                    trigger: Box::new(Trigger::step_begins(Step::Upkeep, Who::Any)),
                    condition: one_exists(
                        ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                    ),
                })),
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Triggering,
                        ObjectFilter::card_in_exile()
                            .among(Objects::named("exiled"))
                            .owned_by(ControllerFilter::TriggeringPlayer)
                            .could_enter_battlefield(ControllerFilter::TriggeringPlayer),
                        1,
                    )
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::Triggering),
                        attached_to: None,
                    },
                ]),
            ),
        ]),
    )
}
