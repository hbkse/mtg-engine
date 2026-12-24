use crate::helpers::*;
use crate::ids::CAVE_OF_TEMPTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Cave of Temptation: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {4}, {T}, Sacrifice this land: Put two +1/+1 counters on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(CAVE_OF_TEMPTATION, "Cave of Temptation")
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(Ability::mana_ability(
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
