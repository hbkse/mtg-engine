use crate::ids::STRIONIC_RESONATOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Strionic Resonator: {2}, {T}: Copy target triggered ability you control. You may choose new targets for the copy. (A triggered ability uses the words "when," "whenever," or "at.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STRIONIC_RESONATOR, "Strionic Resonator", "{2}").with_ability(
        mtg_engine_core::ability::Ability::activated(
            vec![
                mtg_engine_core::ability::Cost::Mana(mtg_engine_core::mana::ManaCost::parse("{2}").unwrap()),
                mtg_engine_core::ability::Cost::Tap,
            ],
            vec![mtg_engine_core::target::TargetSpec::own_stack_ability(true)],
            mtg_engine_core::effect::Effect::CopyAbility { target: Objects::Target(0) },
        )
        .with_text("{2}, {T}: Copy target triggered ability you control. You may choose new targets for the copy."),
    )
}
