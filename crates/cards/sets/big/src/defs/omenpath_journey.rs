use crate::ids::OMENPATH_JOURNEY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Together};

// Omenpath Journey: When this enchantment enters, search your library for up to five land cards that have different names, exile them, then shuffle.
// At the beginning of your end step, choose a card at random exiled with this enchantment and put it onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMENPATH_JOURNEY, "Omenpath Journey", "{3}{G}")
        .with_ability(
            Ability::when_enters(Effect::Search {
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                max: Amount::Fixed(5),
                together: vec![Together::DifferentNames],
                destination: CardDestination::ExileWithSource,
                shuffle: true,
            })
            .with_text("When this enchantment enters, search your library for up to five land cards that have different names, exile them, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::ExiledWithThis,
                        filter: ObjectFilter::card_in_exile(),
                        count: 1,
                    }.named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("At the beginning of your end step, choose a card at random exiled with this enchantment and put it onto the battlefield tapped."),
        )
}
