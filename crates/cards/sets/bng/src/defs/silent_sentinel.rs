use crate::ids::SILENT_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silent Sentinel: Flying
// Whenever this creature attacks, you may return target enchantment card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_SENTINEL,
        "Silent Sentinel",
        "{5}{W}{W}",
        &["Archon"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Enchantment),
            )],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature attacks, you may return target enchantment card from your graveyard to the battlefield."),
    )
}
