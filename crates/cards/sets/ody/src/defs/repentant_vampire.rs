use crate::ids::REPENTANT_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CharacteristicChanges, Condition, Effect, Objects,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Repentant Vampire: Flying
// Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
// Threshold — As long as there are seven or more cards in your graveyard, this creature is white and has "{T}: Destroy target black creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REPENTANT_VAMPIRE,
        "Repentant Vampire",
        "{3}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                what: Aggregate::Count,
            },
            n: 7,
        },
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![Color::White]),
                add_abilities: vec![Ability::activated(
                    vec![mtg_engine_core::ability::Cost::Tap],
                    vec![mtg_engine_core::target::TargetSpec::object(
                        ObjectFilter::creature().color(Color::Black),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                )
                .with_text("{T}: Destroy target black creature.")],
                ..Default::default()
            },
        },
    ))
}
