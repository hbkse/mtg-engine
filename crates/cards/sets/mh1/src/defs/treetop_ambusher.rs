use crate::ids::TREETOP_AMBUSHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Treetop Ambusher: Dash {1}{G} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
// Whenever this creature attacks, target creature you control gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREETOP_AMBUSHER,
        "Treetop Ambusher",
        "{1}{G}",
        &["Elf", "Berserker"],
        2,
        1,
    )
    .dash("{1}{G}")
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().you_control()],
            Effect::pump(0, 1, 1),
        )
        .with_text(
            "Whenever this creature attacks, target creature you control gets +1/+1 until end of turn.",
        ),
    )
}
