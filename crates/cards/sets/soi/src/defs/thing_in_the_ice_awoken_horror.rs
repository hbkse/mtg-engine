use crate::helpers::*;
use crate::ids::THING_IN_THE_ICE_AWOKEN_HORROR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Thing in the Ice: Defender
// This creature enters with four ice counters on it.
// Whenever you cast an instant or sorcery spell, remove an ice counter from this creature. Then if it has no ice counters on it, transform it.
// // Awoken Horror: When this creature transforms into Awoken Horror, return all non-Horror creatures to their owners' hands.
pub fn card() -> CardDefinition {
    let horror = CardDefinition::creature(
        THING_IN_THE_ICE_AWOKEN_HORROR,
        "Awoken Horror",
        "",
        &["Kraken", "Horror"],
        7,
        8,
    )
    .with_color_indicator(&[Color::Blue])
    .with_ability(
        Ability::triggered(
            Trigger::transforms_into_this(),
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::creature().not_subtype("Horror"),
            )),
        )
        .with_text("When this creature transforms into Awoken Horror, return all non-Horror creatures to their owners' hands."),
    );
    CardDefinition::creature(
        THING_IN_THE_ICE_AWOKEN_HORROR,
        "Thing in the Ice",
        "{1}{U}",
        &["Horror"],
        0,
        4,
    )
    .with_keywords(&[mtg_engine_core::ability::Keyword::Defender])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("ice"),
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("ice"),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("ice")),
                        },
                        n: 1,
                    })),
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, remove an ice counter from this creature. Then if it has no ice counters on it, transform it."),
    )
    .with_back_face(horror)
}
