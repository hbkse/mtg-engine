use crate::ids::NEVERWINTER_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Neverwinter Hydra: As this creature enters, roll X d6. It enters with a number of +1/+1 counters on it equal to the total of those results.
// Trample
// Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEVERWINTER_HYDRA,
        "Neverwinter Hydra",
        "{X}{X}{G}{G}",
        &["Hydra"],
        0,
        0,
    )
    // Rules 614.1c / 107.3m: rolled as it enters, X being the spell's.
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::seq(vec![
            Effect::roll_dice(Amount::X, 6).named("total"),
            Effect::EntersWithCounters {
                what: Objects::This,
                filter: ObjectFilter::permanent(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::named("total"),
            },
        ])),
    }))
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::ward("{4}", 0))
}
