use crate::ids::RHUK_HEXGOLD_NABBER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Rhuk, Hexgold Nabber: Trample, haste
// Whenever an equipped creature you control other than Rhuk attacks or dies, you may attach all Equipment attached to that creature to Rhuk.
pub fn card() -> CardDefinition {
    let equipped_other = || {
        ObjectFilter::creature()
            .you_control()
            .equipped(true)
            .other()
    };
    // Once it has died, its Equipment are the ones attached to it as it last
    // existed (rule 603.10a).
    let that_creature = || ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering));
    let equipment = || ObjectFilter::permanent().subtype("Equipment");
    CardDefinition::creature(
        RHUK_HEXGOLD_NABBER,
        "Rhuk, Hexgold Nabber",
        "{2}{R}",
        &["Goblin", "Rebel"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(equipped_other()),
                Trigger::dies(equipped_other()),
            ]),
            vec![],
            Effect::Optional { effect: Box::new(Effect::Attach {
                what: Objects::Matching(equipment().any_of(vec![
                    equipment().attached_to(that_creature()),
                    equipment().was_attached_to(that_creature()),
                ])),
                to: Objects::This,
            }) },
        )
        .with_text("Whenever an equipped creature you control other than Rhuk attacks or dies, you may attach all Equipment attached to that creature to Rhuk."),
    )
}
