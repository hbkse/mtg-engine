use crate::ids::SAWTOOTH_THRESHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Sawtooth Thresher: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// Remove two +1/+1 counters from this creature: It gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAWTOOTH_THRESHER,
        "Sawtooth Thresher",
        "{6}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .sunburst()
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 2,
            }],
            vec![],
            Effect::pump_self(4, 4),
        )
        .with_text(
            "Remove two +1/+1 counters from this creature: It gets +4/+4 until end of turn.",
        ),
    )
}
