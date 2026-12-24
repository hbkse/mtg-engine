use crate::helpers::*;
use crate::ids::ASHLING_THE_PILGRIM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ashling the Pilgrim: {1}{R}: Put a +1/+1 counter on Ashling. If this is the third time this ability has resolved this turn, remove all +1/+1 counters from Ashling, and it deals that much damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHLING_THE_PILGRIM,
        "Ashling the Pilgrim",
        "{1}{R}",
        &["Elemental", "Shaman"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 3,
                    },
                    Effect::seq(vec![
                        // "That much": the number of counters removed.
                        Effect::SetX(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                        }),
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Several(vec![
                                DamageTo::Each(ObjectFilter::creature()),
                                DamageTo::Players(PlayerRef::EachPlayer),
                            ]),
                            amount: Amount::X,
                        },
                    ]),
                ),
            ]),
        )
        .with_text("{1}{R}: Put a +1/+1 counter on Ashling. If this is the third time this ability has resolved this turn, remove all +1/+1 counters from Ashling, and it deals that much damage to each creature and each player."),
    )
}
