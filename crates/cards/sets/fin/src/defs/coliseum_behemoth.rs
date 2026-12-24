use crate::helpers::artifact_or_enchantment;
use crate::ids::COLISEUM_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Coliseum Behemoth: Trample
// When this creature enters, choose one —
// • Destroy target artifact or enchantment.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLISEUM_BEHEMOTH,
        "Coliseum Behemoth",
        "{5}{G}{G}",
        &["Beast"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (vec![], Effect::draw(1)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Destroy target artifact or enchantment.\n• Draw a card."),
    )
}
