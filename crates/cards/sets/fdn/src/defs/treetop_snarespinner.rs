use crate::helpers::*;
use crate::ids::TREETOP_SNARESPINNER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Treetop Snarespinner: Reach. Deathtouch. {2}{G}: Put a +1/+1 counter on target creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREETOP_SNARESPINNER,
        "Treetop Snarespinner",
        "{3}{G}",
        &["Spider"],
        1,
        4,
    )
    .with_keywords(&[Reach, Deathtouch])
    .with_ability(activated(
        vec![mana("{2}{G}")],
        vec![TargetSpec::creature().you_control()],
        plus_counter(0),
        true,
        false,
        None,
    ).with_text("{2}{G}: Put a +1/+1 counter on target creature you control. Activate only as a sorcery."))
}
