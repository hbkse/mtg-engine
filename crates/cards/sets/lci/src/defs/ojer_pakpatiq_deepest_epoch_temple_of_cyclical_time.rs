use crate::helpers::*;
use crate::ids::OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Ojer Pakpatiq, Deepest Epoch: Flying
// Whenever you cast an instant spell from your hand, it gains rebound. (Exile it as it resolves. At the beginning of your next upkeep, you may cast it from exile without paying its mana cost.)
// When Ojer Pakpatiq dies, return it to the battlefield tapped and transformed under its owner's control with three time counters on it.
// // Temple of Cyclical Time: (Transforms from Ojer Pakpatiq, Deepest Epoch.)
// {T}: Add {U}. Remove a time counter from this land.
// {2}{U}, {T}: Transform this land. Activate only if it has no time counters on it and only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME,
        "Ojer Pakpatiq, Deepest Epoch",
        "{2}{U}{U}",
        &["God"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Instant)
                    .cast_from_hand(),
            ),
            vec![],
            // Rule 702.88a: the spell gains rebound.
            Effect::gain_keyword(Objects::Triggering, Keyword::Rebound),
        )
        .with_text("Whenever you cast an instant spell from your hand, it gains rebound."),
    )
    .with_ability(
        Ability::when_dies(
            Effect::put_onto_battlefield_transformed(
                Objects::This,
                PlayerRef::OwnerOfThis,
                Some((named("time"), Amount::Fixed(3))),
            )
            .tapped(),
        )
        .with_text("When Ojer Pakpatiq dies, return it to the battlefield tapped and transformed under its owner's control with three time counters on it."),
    )
    .with_back_face(
        CardDefinition::land(
            OJER_PAKPATIQ_DEEPEST_EPOCH_TEMPLE_OF_CYCLICAL_TIME,
            "Temple of Cyclical Time",
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Blue),
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("time"),
                    count: Amount::Fixed(1),
                },
            ]),
        ))
        .with_ability(temple_transform(
            "{2}{U}",
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_counter(named("time")),
            })),
            "{2}{U}, {T}: Transform this land. Activate only if it has no time counters on it and only as a sorcery.",
        )),
    )
}
