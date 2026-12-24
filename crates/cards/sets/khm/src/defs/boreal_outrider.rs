use crate::ids::BOREAL_OUTRIDER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Boreal Outrider: Whenever you cast a creature spell, if {S} of any of that spell's colors was spent to cast it, that creature enters with an additional +1/+1 counter on it. ({S} is mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOREAL_OUTRIDER, "Boreal Outrider", "{2}{G}", &["Elf", "Warrior"], 3, 2)
        .with_supertype(Supertype::Snow)
        .with_ability(
            // Rules 603.4 / 107.4h: it gets the replacement effect (614.1c,
            // 400.7a).
            Ability::triggered_if(
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::SnowManaOfItsColorsSpentToCast,
                    },
                    n: 1,
                },
                vec![],
                Effect::gain_ability(
                    Objects::Triggering,
                    Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                        condition: None,
                    }),
                ),
            )
            .with_text("Whenever you cast a creature spell, if {S} of any of that spell's colors was spent to cast it, that creature enters with an additional +1/+1 counter on it."),
        )
}
