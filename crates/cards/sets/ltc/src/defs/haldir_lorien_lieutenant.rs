use crate::helpers::*;
use crate::ids::HALDIR_LORIEN_LIEUTENANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Haldir, Lórien Lieutenant: Haldir enters with X +1/+1 counters on it.
// Vigilance
// {5}{G}: Until end of turn, other Elves you control gain vigilance and get +1/+1 for each +1/+1 counter on Haldir.
pub fn card() -> CardDefinition {
    let other_elves = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Elf")
                .you_control()
                .other(),
        )
    };
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(HALDIR_LORIEN_LIEUTENANT, "Haldir, Lórien Lieutenant", "{X}{G}", &["Elf", "Soldier"], 0, 0)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![mana("{5}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(other_elves(), Keyword::Vigilance),
                    Effect::Pump {
                        what: other_elves(),
                        power: counters(),
                        toughness: counters(),
                    },
                ]),
            )
            .with_text("{5}{G}: Until end of turn, other Elves you control gain vigilance and get +1/+1 for each +1/+1 counter on Haldir."),
        )
}
