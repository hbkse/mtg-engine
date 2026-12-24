use crate::helpers::*;
use crate::ids::PUSH_PULL;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Push // Pull
// Push: Destroy target tapped creature.
// Pull: Put up to two target creature cards from a single graveyard onto the battlefield under your control. They gain haste until end of turn. Sacrifice them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let id = PUSH_PULL;
    // Rules 709.1 / 709.3: a split card of two sorceries.
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Push", "{1}{W/B}").spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Destroy(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Pull", "{4}{B/R}{B/R}").spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(mtg_engine_core::card::CardType::Creature),
                )
                .optional(),
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(mtg_engine_core::card::CardType::Creature),
                )
                .optional()
                .same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::EachTarget,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                Effect::gain_keyword(Objects::named("entered"), Haste),
                // Rule 603.7c: "them" are the creatures just put onto the battlefield.
                at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
            ]),
        ),
    )
}
