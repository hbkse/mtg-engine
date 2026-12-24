use crate::ids::CHRONOZOA;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chronozoa: Flying
// Vanishing 3 (This creature enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this creature dies, if it had no time counters on it, create two tokens that are copies of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHRONOZOA, "Chronozoa", "{3}{U}", &["Illusion"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .vanishing(Some(3))
        .with_ability(
            // Whether it had a time counter is judged as it last existed
            // (rule 603.10a).
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_counter(CounterKind::time()),
                })),
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Triggering,
                    count: Amount::Fixed(2),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: Some(PlayerRef::Controller),
                    except: CopyExceptions::default(),
},
            )
            .with_text("When this creature dies, if it had no time counters on it, create two tokens that are copies of it."),
        )
}
