use crate::ids::GRUNN_THE_LONELY_KING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Grunn, the Lonely King: Kicker {3} (You may pay an additional {3} as you cast this spell.)
// If Grunn was kicked, it enters with five +1/+1 counters on it.
// Whenever Grunn attacks alone, double its power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUNN_THE_LONELY_KING,
        "Grunn, the Lonely King",
        "{4}{G}{G}",
        &["Ape", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::kicker("{3}"))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(5),
        condition: Some(Condition::Kicked),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            // Rules 701.10a-b: +X/+Y, X and Y its power and toughness.
            Effect::double_power_toughness(Objects::This),
        )
        .with_text(
            "Whenever Grunn attacks alone, double its power and toughness until end of turn.",
        ),
    )
}
