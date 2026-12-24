use crate::ids::SHIPBREAKER_KRAKEN;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shipbreaker Kraken: {6}{U}{U}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, tap up to four target creatures. Those creatures don't untap during their controllers' untap steps for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIPBREAKER_KRAKEN,
        "Shipbreaker Kraken",
        "{4}{U}{U}",
        &["Kraken"],
        6,
        6,
    )
    .with_ability(Ability::monstrosity(4, "{6}{U}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![TargetSpec::object(ObjectFilter::creature()).up_to(Amount::Fixed(4))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                // Rule 611.2b: while you control this creature.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::restrict(
                        Objects::EachTarget,
                        Restriction::DoesntUntap,
                    )),
                },
            ]),
        )
        .with_text("When this creature becomes monstrous, tap up to four target creatures. Those creatures don't untap during their controllers' untap steps for as long as you control this creature."),
    )
}
