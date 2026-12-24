use crate::helpers::*;
use crate::ids::OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Ojer Taq, Deepest Foundation: Vigilance
// If one or more creature tokens would be created under your control, three times that many of those tokens are created instead.
// When Ojer Taq dies, return it to the battlefield tapped and transformed under its owner's control.
// // Temple of Civilization: (Transforms from Ojer Taq, Deepest Foundation.)
// {T}: Add {W}.
// {2}{W}, {T}: Transform this land. Activate only if you attacked with three or more creatures this turn and only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION,
        "Ojer Taq, Deepest Foundation",
        "{4}{W}{W}",
        &["God"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    // Rule 614.1a: the same creation, three times as many.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: Some(ObjectFilter::creature()),
        },
        instead: Instead::Triple,
    }))
    .with_ability(
        Ability::when_dies(
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::OwnerOfThis, None)
                .tapped(),
        )
        .with_text("When Ojer Taq dies, return it to the battlefield tapped and transformed under its owner's control."),
    )
    .with_back_face(
        CardDefinition::land(
            OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION,
            "Temple of Civilization",
        )
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(temple_transform(
            "{2}{W}",
            Condition::attacked_with_creatures_this_turn(3),
            "{2}{W}, {T}: Transform this land. Activate only if you attacked with three or more creatures this turn and only as a sorcery.",
        )),
    )
}
