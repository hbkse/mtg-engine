use crate::ids::MONOMANIA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Monomania: Target player chooses a card in their hand and discards the rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONOMANIA, "Monomania", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: ObjectFilter::card_in_hand().controlled_by_target(0),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            // Rule 701.9a: every other card in that hand.
            Effect::DiscardObjects(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .controlled_by_target(0)
                    .other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
