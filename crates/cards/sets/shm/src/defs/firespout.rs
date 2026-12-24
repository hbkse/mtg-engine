use crate::ids::FIRESPOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Firespout: Firespout deals 3 damage to each creature without flying if {R} was spent to cast this spell and 3 damage to each creature with flying if {G} was spent to cast this spell. (Do both if {R}{G} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h: judged on resolution from the mana spent on the spell.
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    let hit = |filter: ObjectFilter| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(filter),
        amount: Amount::Fixed(3),
    };
    CardDefinition::sorcery(FIRESPOUT, "Firespout", "{2}{R/G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::Red),
                hit(ObjectFilter::creature().with(!Predicate::Keyword(Keyword::Flying))),
            ),
            Effect::when(
                spent(ManaType::Green),
                hit(ObjectFilter::creature().with(Predicate::Keyword(Keyword::Flying))),
            ),
        ]),
    )
}
