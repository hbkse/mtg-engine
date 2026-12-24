use crate::helpers::*;
use crate::ids::SHE_HULK_JADE_DEFENDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// She-Hulk, Jade Defender: Reach, trample
// Power-up — {4}{G}{G}: Destroy up to one target artifact or enchantment. Put a +1/+1 counter on She-Hulk. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHE_HULK_JADE_DEFENDER,
        "She-Hulk, Jade Defender",
        "{3}{G}",
        &["Gamma", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(
        Ability::power_up(
            vec![mana("{4}{G}{G}")],
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::plus_one_counters_on_self(1),
            ]),
        )
        .with_text("Power-up — {4}{G}{G}: Destroy up to one target artifact or enchantment. Put a +1/+1 counter on She-Hulk."),
    )
}
