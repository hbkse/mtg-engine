use crate::helpers::*;
use crate::ids::SIN_UNENDING_CATACLYSM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sin, Unending Cataclysm: Flying, trample
// As Sin enters, remove all counters from any number of artifacts, creatures, and enchantments. Sin enters with X +1/+1 counters on it, where X is twice the number of counters removed this way.
// When Sin dies, put its counters on target creature you control, then shuffle this card into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIN_UNENDING_CATACLYSM, "Sin, Unending Cataclysm", "{5}{G}{U}", &["Leviathan", "Avatar"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        // Rules 614.12a / 614.1c: done as it enters. Only permanents with
        // counters are offered: choosing another would do nothing.
        .with_ability(Ability::as_enters_may_choose_any_number(
            ObjectFilter::permanent()
                .any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                ])
                .with_any_counter(),
            Effect::seq(vec![
                Effect::RemoveAllCounters(Objects::named("chosen")).named("removed"),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Scaled(Box::new(Amount::named("removed")), 2),
                },
            ]),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::PutItsCounters {
                        from: Objects::This,
                        on: Objects::Target(0),
                    },
                    Effect::PutIntoLibrary {
                        what: Objects::This,
                        position: LibraryPosition::Shuffled,
                    },
                ]),
            )
            .with_text("When Sin dies, put its counters on target creature you control, then shuffle this card into its owner's library."),
        )
}
