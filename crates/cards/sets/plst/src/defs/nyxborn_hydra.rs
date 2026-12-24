use crate::ids::NYXBORN_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Nyxborn Hydra: Bestow {X}{G}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Reach, trample
// This permanent enters with X +1/+1 counters on it.
// Enchanted creature gets +1/+1 for each +1/+1 counter on this Aura and has reach and trample.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(NYXBORN_HYDRA, "Nyxborn Hydra", "{X}{G}", &["Hydra"], 0, 1)
        .also_type(CardType::Enchantment)
        .bestow("{X}{G}{G}")
        .with_keywords(&[Keyword::Reach, Keyword::Trample])
        // Rules 614.1c / 107.3m: the X of whichever cost was paid.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: counters(),
            toughness: counters(),
        }))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
