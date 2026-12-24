use crate::ids::ARCHON_OF_FALLING_STARS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Archon of Falling Stars: Flying
// When this creature dies, you may return target enchantment card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_FALLING_STARS,
        "Archon of Falling Stars",
        "{4}{W}{W}",
        &["Archon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Enchantment),
            )],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("When this creature dies, you may return target enchantment card from your graveyard to the battlefield."),
    )
}
