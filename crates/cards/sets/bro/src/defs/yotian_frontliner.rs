use crate::helpers::*;
use crate::ids::YOTIAN_FRONTLINER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Yotian Frontliner: Whenever this creature attacks, another target creature you control gets +1/+1 until end of turn.
// Unearth {W} ({W}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOTIAN_FRONTLINER,
        "Yotian Frontliner",
        "{1}",
        &["Soldier"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::pump(0, 1, 1),
        )
        .with_text("Whenever this creature attacks, another target creature you control gets +1/+1 until end of turn."),
    )
    .with_ability(Ability::unearth("{W}"))
}
