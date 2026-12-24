use crate::ids::MISTBIND_CLIQUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mistbind Clique: Flash
// Flying
// Champion a Faerie (When this enters, sacrifice it unless you exile another Faerie you control. When this leaves the battlefield, that card returns to the battlefield.)
// When a Faerie is championed with this creature, tap all lands target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTBIND_CLIQUE,
        "Mistbind Clique",
        "{3}{U}",
        &["Faerie", "Wizard"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .champion(ObjectFilter::permanent().subtype("Faerie"), "a Faerie")
    .with_ability(
        Ability::triggered(
            Trigger::championed(ObjectFilter::permanent().subtype("Faerie")),
            vec![TargetSpec::player()],
            Effect::Tap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by_target(0),
            )),
        )
        .with_text(
            "When a Faerie is championed with this creature, tap all lands target player controls.",
        ),
    )
}
