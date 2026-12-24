use crate::helpers::*;
use crate::ids::ARCHFIENDS_VESSEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Archfiend's Vessel: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// When this creature enters, if it entered from your graveyard or you cast it from your graveyard, exile it. If you do, create a 5/5 black Demon creature token with flying.
pub fn card() -> CardDefinition {
    // "Your graveyard": a card leaves or is cast from its owner's graveyard,
    // so the Vessel must be yours.
    let entered_from_your_graveyard = Trigger::On(
        EventFilter::enters(ObjectFilter::attached_self().you_own()).from(FilterZone::Graveyard),
    );
    let cast_from_your_graveyard = Trigger::enters(
        ObjectFilter::attached_self()
            .you_own()
            .cast_from(FilterZone::Graveyard)
            // Rule 601.2a: and you cast it.
            .cast_by(ControllerFilter::You),
    );
    CardDefinition::creature(
        ARCHFIENDS_VESSEL,
        "Archfiend's Vessel",
        "{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![entered_from_your_graveyard, cast_from_your_graveyard]),
            vec![],
            Effect::seq(vec![
                // Rule 400.7: "it" is the permanent; `Objects::This` would
                // follow the card to the graveyard if it died first.
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                // "If you do": only if the Vessel was exiled.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_exile().among(Objects::named("exiled"))),
                        n: 1,
                    },
                    Effect::create_tokens(token("m21", token_ids::DEMON_5_5_BLACK), 1),
                ),
            ]),
        )
        .with_text("When this creature enters, if it entered from your graveyard or you cast it from your graveyard, exile it. If you do, create a 5/5 black Demon creature token with flying."),
    )
}
