use crate::helpers::*;
use crate::ids::SUPPLEMENTATION_NODE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Supplementation Node: Artifact creatures you control have "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPPLEMENTATION_NODE,
        "Supplementation Node",
        "{2}{W}",
        &["Borg"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(have(
        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    ))
}
