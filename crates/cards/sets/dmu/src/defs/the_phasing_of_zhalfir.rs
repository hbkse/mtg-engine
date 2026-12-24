use crate::helpers::*;
use crate::ids::THE_PHASING_OF_ZHALFIR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CantPhaseIn, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The Phasing of Zhalfir: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I, II — Another target nonland permanent phases out. It can't phase in for as long as you control this Saga.
// III — Destroy all creatures. For each creature destroyed this way, its controller creates a 2/2 black Phyrexian creature token.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_PHASING_OF_ZHALFIR, "The Phasing of Zhalfir", "{2}{U}{U}")
        .with_ability(Ability::read_ahead())
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::object(nonland_permanent().other())],
                // Rules 702.26a / 611.2b: it skips its controller's untap
                // steps while you control this Saga.
                Effect::PhaseOut {
                    what: Objects::Target(0),
                    cant_phase_in: Some(CantPhaseIn::ForAsLongAs(ForAsLongAs::YouControlSource)),
                },
            )
            .with_text("I, II — Another target nonland permanent phases out. It can't phase in for as long as you control this Saga."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
                    // Rule 701.8a: destroyed, wherever it went (614.6: an
                    // "exile instead" still destroyed it); its controller as
                    // it was destroyed: the event's creature as it last
                    // existed on the battlefield.
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::create_tokens_for(
                            PlayerRef::ThatPlayer,
                            token("dmu", token_ids::PHYREXIAN),
                            Amount::CountEvents {
                                event: EventFilter::new(EventKind::Destroyed)
                                    .object(
                                        ObjectFilter::in_zone(FilterZone::Any)
                                            .with_type(CardType::Creature),
                                    )
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                                window: Window::ThisResolution,
                            },
                        )),
                    },
                ]),
            )
            .with_text("III — Destroy all creatures. For each creature destroyed this way, its controller creates a 2/2 black Phyrexian creature token."),
        )
}
