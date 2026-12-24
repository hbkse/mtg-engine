use crate::helpers::*;
use crate::ids::REQUISITION_RAID;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Requisition Raid: Spree (Choose one or more additional costs.)
// + {1} — Destroy target artifact.
// + {1} — Destroy target enchantment.
// + {1} — Put a +1/+1 counter on each creature target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REQUISITION_RAID, "Requisition Raid", "{W}").spree(vec![
        (
            "{1}",
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            "{1}",
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            "{1}",
            vec![TargetSpec::player()],
            plus_one_counter_on(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            )),
        ),
    ])
}
