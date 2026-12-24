use crate::helpers::*;
use crate::ids::CAPTIVATING_CAVE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Captivating Cave: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {4}, {T}, Sacrifice this land: Put two +1/+1 counters on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(CAPTIVATING_CAVE, "Captivating Cave")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            )
            .with_text("{4}, {T}, Sacrifice this land: Put two +1/+1 counters on target creature. Activate only as a sorcery."),
        )
}
