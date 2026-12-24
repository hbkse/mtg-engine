use crate::helpers::*;
use crate::ids::KING_OF_THE_OATHBREAKERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// King of the Oathbreakers: Flying
// Whenever King of the Oathbreakers or another Spirit you control becomes the target of a spell, it phases out. (Treat it and anything attached to it as though they don't exist until your next turn.)
// Whenever King of the Oathbreakers or another Spirit you control phases in, create a tapped 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    // This one, whatever its types, or another Spirit.
    let these = || {
        ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent().subtype("Spirit"),
        ])
    };
    CardDefinition::creature(
        KING_OF_THE_OATHBREAKERS,
        "King of the Oathbreakers",
        "{2}{W}{B}",
        &["Spirit", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(these())
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            // The event is about the spell; what it targeted is the other
            // object.
            Effect::phase_out(Objects::TriggeringOther),
        )
        .with_text("Whenever King of the Oathbreakers or another Spirit you control becomes the target of a spell, it phases out. (Treat it and anything attached to it as though they don't exist until your next turn.)"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::phases_in(these()),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("ltr", token_ids::SPIRIT_1_1_WHITE_FLYING)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever King of the Oathbreakers or another Spirit you control phases in, create a tapped 1/1 white Spirit creature token with flying."),
    )
}
