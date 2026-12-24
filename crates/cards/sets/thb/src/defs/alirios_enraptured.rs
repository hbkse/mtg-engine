use crate::helpers::*;
use crate::ids::ALIRIOS_ENRAPTURED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Alirios, Enraptured: Alirios enters tapped.
// Alirios doesn't untap during your untap step if you control a Reflection.
// When Alirios enters, create a 3/2 blue Reflection creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALIRIOS_ENRAPTURED,
        "Alirios, Enraptured",
        "{2}{U}",
        &["Human"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .subtype("Reflection")
                .you_control(),
        ),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("thb", token_ids::REFLECTION),
            1,
        ))
        .with_text("When Alirios enters, create a 3/2 blue Reflection creature token."),
    )
}
