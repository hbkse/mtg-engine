use crate::ids::GLAMER_SPINNERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Glamer Spinners: Flash
// Flying
// When this creature enters, attach all Auras enchanting target permanent to another permanent with the same controller.
pub fn card() -> CardDefinition {
    let auras_on_target = || {
        ObjectFilter::permanent()
            .subtype("Aura")
            .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0)))
    };
    CardDefinition::creature(
        GLAMER_SPINNERS,
        "Glamer Spinners",
        "{4}{W/U}",
        &["Faerie", "Wizard"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent()],
            Effect::seq(vec![
                // Rules 701.3a-b / 303.4: chosen as it resolves, a
                // permanent every one of the Auras can enchant.
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .controlled_by_target_or_its_controller(0)
                        .other_than_target(0)
                        .attachable_by_all(Objects::Matching(auras_on_target())),
                    1,
                ).named("chosen"),
                Effect::Attach {
                    what: Objects::Matching(auras_on_target()),
                    to: Objects::named("chosen"),
                },
            ]),
        )
        .with_text("When this creature enters, attach all Auras enchanting target permanent to another permanent with the same controller."),
    )
}
