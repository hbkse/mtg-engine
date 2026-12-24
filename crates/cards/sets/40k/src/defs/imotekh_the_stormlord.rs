use crate::helpers::*;
use crate::ids::IMOTEKH_THE_STORMLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Imotekh the Stormlord: Phaeron — Whenever one or more artifact cards leave your graveyard, create two 2/2 black Necron Warrior artifact creature tokens.
// Grand Strategist — At the beginning of combat on your turn, another target artifact creature you control gets +2/+2 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMOTEKH_THE_STORMLORD,
        "Imotekh the Stormlord",
        "{2}{B}{B}",
        &["Necron"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .you_own()
                            .with_type(CardType::Artifact),
                    ),
            ),
            vec![],
            Effect::create_tokens(token("40k", token_ids::NECRON_WARRIOR), 2),
        )
        .with_text("Phaeron — Whenever one or more artifact cards leave your graveyard, create two 2/2 black Necron Warrior artifact creature tokens."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .you_control()
                    .other(),
            )],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
            ]),
        )
        .with_text("Grand Strategist — At the beginning of combat on your turn, another target artifact creature you control gets +2/+2 and gains menace until end of turn."),
    )
}
