use crate::ids::SOLARION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Solarion: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// {T}: Double the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOLARION, "Solarion", "{7}", &["Construct"], 0, 0)
        .also_type(CardType::Artifact)
        .sunburst()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::DoubleCounters {
                    on: Objects::This,
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
            )
            .with_text("{T}: Double the number of +1/+1 counters on this creature."),
        )
}
