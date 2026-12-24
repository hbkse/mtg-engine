use crate::ids::STRATEGIC_BETRAYAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strategic Betrayal: Target opponent exiles a creature they control and their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRATEGIC_BETRAYAL, "Strategic Betrayal", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: ObjectFilter::creature().controlled_by_target(0),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            )),
        ]),
    )
}
