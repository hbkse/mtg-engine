use crate::helpers::*;
use crate::ids::SMOKE_SPIRITS_AID;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Smoke Spirits' Aid: For each of up to X target creatures, create a red Aura enchantment token named Smoke Blessing attached to that creature. Those tokens have enchant creature and "When enchanted creature dies, it deals 1 damage to its controller and you create a Treasure token."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SMOKE_SPIRITS_AID, "Smoke Spirits' Aid", "{X}{R}").spell(
        vec![TargetSpec::creature().up_to_x()],
        // Rule 303.4i: none for a creature it can't be attached to (ruling).
        Effect::create_tokens(token("nec", token_ids::SMOKE_BLESSING), 1)
            .attached_to(Objects::EachTarget),
    )
}
