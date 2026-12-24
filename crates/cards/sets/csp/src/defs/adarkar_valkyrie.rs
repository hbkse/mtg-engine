use crate::ids::ADARKAR_VALKYRIE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Adarkar Valkyrie: Flying, vigilance
// {T}: When target creature other than this creature dies this turn, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADARKAR_VALKYRIE,
        "Adarkar Valkyrie",
        "{4}{W}{W}",
        &["Angel"],
        4,
        5,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            // Rule 603.7b: a delayed trigger this turn; its Target(0) is the
            // card the creature became.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
            )
            .this_turn(),
        )
        .with_text("{T}: When target creature other than this creature dies this turn, return that card to the battlefield under your control."),
    )
}
