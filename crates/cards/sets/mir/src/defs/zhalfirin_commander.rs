use crate::helpers::*;
use crate::ids::ZHALFIRIN_COMMANDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zhalfirin Commander: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {1}{W}{W}: Target Knight creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHALFIRIN_COMMANDER,
        "Zhalfirin Commander",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Knight"),
            )],
            Effect::pump(0, 1, 1),
        )
        .with_text("{1}{W}{W}: Target Knight creature gets +1/+1 until end of turn."),
    )
}
