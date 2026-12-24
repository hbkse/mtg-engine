use crate::ids::CALL_TO_THE_VOID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Call to the Void: Each player secretly chooses a creature they control and a creature they don't control. Then those choices are revealed. Destroy each creature chosen this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_TO_THE_VOID, "Call to the Void", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::SecretlyChooseObjects {
                players: PlayerRef::EachPlayer,
                filters: vec![
                    ObjectFilter::creature()
                        .with(Predicate::Controller(ControllerFilter::ThatPlayer)),
                    ObjectFilter::creature()
                        .with(!Predicate::Controller(ControllerFilter::ThatPlayer)),
                ],
            }
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
        ]),
    )
}
