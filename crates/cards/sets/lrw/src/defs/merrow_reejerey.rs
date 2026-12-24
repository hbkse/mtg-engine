use crate::ids::MERROW_REEJEREY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merrow Reejerey: Other Merfolk creatures you control get +1/+1.
// Whenever you cast a Merfolk spell, you may tap or untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_REEJEREY,
        "Merrow Reejerey",
        "{2}{U}",
        &["Merfolk", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .subtype("Merfolk")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Merfolk")),
            vec![TargetSpec::permanent()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("Whenever you cast a Merfolk spell, you may tap or untap target permanent."),
    )
}
