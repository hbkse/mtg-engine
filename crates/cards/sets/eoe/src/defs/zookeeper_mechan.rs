use crate::helpers::*;
use crate::ids::ZOOKEEPER_MECHAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zookeeper Mechan: {T}: Add {R}.
// {6}{R}: Target creature you control gets +4/+0 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOOKEEPER_MECHAN,
        "Zookeeper Mechan",
        "{1}{R}",
        &["Robot"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::tap_for_mana(ManaType::Red))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{6}{R}")],
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::pump(0, 4, 0),
        )
        .with_text(
            "{6}{R}: Target creature you control gets +4/+0 until end of turn. Activate only as a sorcery.",
        ),
    )
}
