use crate::helpers::*;
use crate::ids::STORM_HERALD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Storm Herald: Haste
// When this creature enters, return any number of Aura cards from your graveyard to the battlefield attached to creatures you control. Exile those Auras at the beginning of your next end step. If those Auras would leave the battlefield, exile them instead of putting them anywhere else.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_HERALD,
        "Storm Herald",
        "{2}{R}",
        &["Human", "Shaman"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::card_in_graveyard().you_own().subtype("Aura"),
            )
            .named("chosen"),
            // Rule 303.4f: each Aura attached to a creature you control
            // of your choice as it enters (303.4g: with none, it stays).
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: Some(Objects::Matching(creatures_you_control())),
            }
            .named("entered"),
            Effect::exile_instead_of_leaving(Objects::named("entered")),
            // Rule 603.7a: "your next end step".
            Effect::Delayed {
                at: DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                effect: Box::new(Effect::exile(Objects::named("entered"))),
                targets: vec![],
                this_turn: false,
            },
        ]))
        .with_text("When this creature enters, return any number of Aura cards from your graveyard to the battlefield attached to creatures you control. Exile those Auras at the beginning of your next end step. If those Auras would leave the battlefield, exile them instead of putting them anywhere else."),
    )
}
