use crate::helpers::*;
use crate::ids::MARTYRS_SOUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Martyr's Soul: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, if you control no tapped lands, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARTYRS_SOUL,
        "Martyr's Soul",
        "{2}{W}",
        &["Spirit", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .tapped(true),
            ))),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("When this creature enters, if you control no tapped lands, put two +1/+1 counters on it."),
    )
}
