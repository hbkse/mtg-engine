use crate::helpers::*;
use crate::ids::GISA_GLORIOUS_RESURRECTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Gisa, Glorious Resurrector: If a creature an opponent controls would die, exile it instead.
// At the beginning of your upkeep, put all creature cards exiled with Gisa onto the battlefield under your control. They gain decayed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GISA_GLORIOUS_RESURRECTOR,
        "Gisa, Glorious Resurrector",
        "{2}{B}{B}",
        &["Human", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().opponent_controls(),
        },
        instead: Instead::ExileWithSource(None),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                    ),
                    owner_controls: false,
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                gains_keyword_indefinitely(Objects::named("entered"), Keyword::Decayed),
            ]),
        )
        .with_text("At the beginning of your upkeep, put all creature cards exiled with Gisa onto the battlefield under your control. They gain decayed."),
    )
}
