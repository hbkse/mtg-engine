use crate::helpers::*;
use crate::ids::ACADEMY_INSTRUCTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Academy Instructor: This creature gets +1/+0 for each Officer token you control.
// Whenever you cast a noncreature spell, create a 1/1 red Officer creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACADEMY_INSTRUCTOR,
        "Academy Instructor",
        "{2}{R}",
        &["Bolian", "Officer"],
        0,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::permanent()
                .subtype("Officer")
                .token(true)
                .you_control(),
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::create_tokens(token("trk", token_ids::OFFICER), 1),
        )
        .with_text(
            "Whenever you cast a noncreature spell, create a 1/1 red Officer creature token.",
        ),
    )
}
