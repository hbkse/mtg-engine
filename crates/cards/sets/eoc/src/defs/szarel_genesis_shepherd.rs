use crate::ids::SZAREL_GENESIS_SHEPHERD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Szarel, Genesis Shepherd: Flying
// You may play lands from your graveyard.
// Whenever you sacrifice another nontoken permanent during your turn, put a number of +1/+1 counters equal to Szarel's power on up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SZAREL_GENESIS_SHEPHERD,
        "Szarel, Genesis Shepherd",
        "{2}{B}{R}{G}",
        &["Insect", "Druid"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Land),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::sacrificed(
                    ObjectFilter::permanent()
                        .token(false)
                        .you_control()
                        .other(),
                )),
                condition: Condition::YourTurn,
            },
            // "Other" than Szarel.
            vec![TargetSpec::creature().other().optional()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever you sacrifice another nontoken permanent during your turn, put a number of +1/+1 counters equal to Szarel's power on up to one other target creature."),
    )
}
