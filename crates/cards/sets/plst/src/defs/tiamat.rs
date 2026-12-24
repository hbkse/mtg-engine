use crate::ids::TIAMAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Tiamat: Flying
// When Tiamat enters, if you cast it, search your library for up to five Dragon cards not named Tiamat that each have different names, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIAMAT,
        "Tiamat",
        "{2}{W}{U}{B}{R}{G}",
        &["Dragon", "God"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .subtype("Dragon")
                    .except(ObjectFilter::card_in_library().named("Tiamat")),
                max: Amount::Fixed(5),
                together: vec![Together::DifferentNames],
                destination: CardDestination::Hand,
            },
        )
        .with_text("When Tiamat enters, if you cast it, search your library for up to five Dragon cards not named Tiamat that each have different names, reveal them, put them into your hand, then shuffle."),
    )
}
