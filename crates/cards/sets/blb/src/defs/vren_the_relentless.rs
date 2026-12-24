use crate::helpers::*;
use crate::ids::VREN_THE_RELENTLESS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::turn::Step;

// Vren, the Relentless: Ward {2}
// If a creature an opponent controls would die, exile it instead.
// At the beginning of each end step, create X 1/1 black Rat creature tokens with "This token gets +1/+1 for each other Rat you control," where X is the number of creatures that were exiled under your opponents' control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VREN_THE_RELENTLESS,
        "Vren, the Relentless",
        "{2}{U}{B}",
        &["Rat", "Rogue"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: opponents_creature(),
        },
        instead: Instead::Exile,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("blb", token_ids::RAT_1_1_BLACK_THIS_CREATURE_GETS_1)),
                count: Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Exile)
                        .object(opponents_creature()),
                    window: Window::ThisTurn,
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("At the beginning of each end step, create X 1/1 black Rat creature tokens with \"This token gets +1/+1 for each other Rat you control,\" where X is the number of creatures that were exiled under your opponents' control this turn."),
    )
}
