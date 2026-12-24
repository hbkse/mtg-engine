use crate::ids::EXIT_SPECIALIST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Exit Specialist: This creature can't be blocked by creatures with power 3 or greater.
// Disguise {1}{U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, return another target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXIT_SPECIALIST, "Exit Specialist", "{1}{U}", &["Human", "Detective"], 2, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
        }))
        .with_ability(Ability::disguise("{1}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature is turned face up, return another target creature to its owner's hand."),
        )
}
