use crate::helpers::*;
use crate::ids::RING_OF_THE_LUCII;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::TargetSpec;

// Ring of the Lucii: {T}: Add {C}{C}.
// {2}, {T}, Pay 1 life: Tap target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RING_OF_THE_LUCII, "Ring of the Lucii", "{4}")
        .legendary()
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::PayLife(1)],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{2}, {T}, Pay 1 life: Tap target nonland permanent."),
        )
}
