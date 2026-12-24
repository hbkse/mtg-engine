use crate::ids::FORUM_FAMILIAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forum Familiar: Disguise {1}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, return another target permanent you control to its owner's hand and put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FORUM_FAMILIAR, "Forum Familiar", "{W}", &["Cat"], 1, 1)
        .with_ability(Ability::disguise("{1}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![TargetSpec::object(ObjectFilter::permanent().you_control().other())],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    Effect::plus_one_counters_on_self(1),
                ]),
            )
            .with_text("When this creature is turned face up, return another target permanent you control to its owner's hand and put a +1/+1 counter on this creature."),
        )
}
