use crate::helpers::*;
use crate::ids::MINISTER_OF_PAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Minister of Pain: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINISTER_OF_PAIN, "Minister of Pain", "{2}{B}", &["Human", "Shaman"], 2, 3)
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![],
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("When this creature exploits a creature, creatures your opponents control get -1/-1 until end of turn."),
    )
}
