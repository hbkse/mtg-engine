use crate::helpers::*;
use crate::ids::GLADE_WATCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glade Watcher: Defender
// Formidable — {G}: This creature can attack this turn as though it didn't have defender. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLADE_WATCHER, "Glade Watcher", "{1}{G}", &["Elemental"], 3, 3)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    }),
            ..ActivatedAbility::new(vec![mana("{G}")], vec![], Effect::gain_ability(Objects::This, Ability::Static(StaticAbility::AttackAsThoughNoDefender { filter: ObjectFilter::attached_self() })))
        })
        .with_text("Formidable — {G}: This creature can attack this turn as though it didn't have defender. Activate only if creatures you control have total power 8 or greater."))
}
