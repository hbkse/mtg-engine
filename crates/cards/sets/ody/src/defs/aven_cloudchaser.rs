use crate::ids::AVEN_CLOUDCHASER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aven Cloudchaser: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_CLOUDCHASER,
        "Aven Cloudchaser",
        "{3}{W}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target enchantment."),
    )
}
