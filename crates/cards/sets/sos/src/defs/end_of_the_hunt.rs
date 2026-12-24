use crate::ids::END_OF_THE_HUNT;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// End of the Hunt: Target opponent exiles a creature or planeswalker they control with the greatest mana value among creatures and planeswalkers they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(END_OF_THE_HUNT, "End of the Hunt", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: creature_or_planeswalker()
                    .controlled_by_target(0)
                    .mana_value_amount(Amount::Aggregate {
                        over: Objects::Matching(creature_or_planeswalker().controlled_by_target(0)),
                        what: Aggregate::GreatestManaValue,
                    }),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
        ]),
    )
}

/// "Creature or planeswalker".
fn creature_or_planeswalker() -> ObjectFilter {
    ObjectFilter::creature().with_type(Planeswalker)
}
