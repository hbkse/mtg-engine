use crate::helpers::*;
use crate::ids::MAGNANIMOUS_MAGISTRATE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Magnanimous Magistrate: This creature enters with five reprieve counters on it.
// Whenever another nontoken creature you control dies, if its mana value was 1 or greater, you may remove that many reprieve counters from this creature. If you do, return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    let its_mana_value = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(MAGNANIMOUS_MAGISTRATE, "Magnanimous Magistrate", "{5}{W}", &["Human", "Advisor"], 3, 4)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("reprieve"),
            count: Amount::Fixed(5),
            condition: None,
        }))
        .with_ability(Ability::triggered_if(
            Trigger::dies(creatures_you_control().other().token(false)),
            // Rule 603.10a: as it last existed on the battlefield.
            Condition::AmountAtLeast { amount: its_mana_value(), n: 1 },
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::Matching(ObjectFilter::attached_self()),
                        counter: named("reprieve"),
                        count: its_mana_value(),
                    }),
                    // Rule 118.3: that many, or it can't be done.
                    payable: Some(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(Amount::Aggregate {
                                over: Objects::Matching(ObjectFilter::attached_self()),
                                what: Aggregate::TotalCounters(named("reprieve")),
                            }),
                            Box::new(its_mana_value()),
                        ),
                        n: 0,
                    }),
                },
                then: Some(Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                })),
                otherwise: None,
            },
        ).with_text("Whenever another nontoken creature you control dies, if its mana value was 1 or greater, you may remove that many reprieve counters from this creature. If you do, return that card to the battlefield under its owner's control."))
}
