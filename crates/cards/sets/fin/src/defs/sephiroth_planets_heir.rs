use crate::helpers::*;
use crate::ids::SEPHIROTH_PLANETS_HEIR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Sephiroth, Planet's Heir: Vigilance (Attacking doesn't cause this creature to tap.)
// When Sephiroth enters, creatures your opponents control get -2/-2 until end of turn.
// Whenever a creature an opponent controls dies, put a +1/+1 counter on Sephiroth.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEPHIROTH_PLANETS_HEIR,
        "Sephiroth, Planet's Heir",
        "{4}{U}{B}",
        &["Human", "Avatar", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(opponents_creatures()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        })
        .with_text(
            "When Sephiroth enters, creatures your opponents control get -2/-2 until end of turn.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creatures()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on Sephiroth.",
        ),
    )
}
