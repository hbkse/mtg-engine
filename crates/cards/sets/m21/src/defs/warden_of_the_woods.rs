use crate::ids::WARDEN_OF_THE_WOODS;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Warden of the Woods: Vigilance (Attacking doesn't cause this creature to tap.)
// Whenever this creature becomes the target of a spell or ability an opponent controls, you may draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDEN_OF_THE_WOODS,
        "Warden of the Woods",
        "{4}{G}{G}",
        &["Treefolk"],
        5,
        7,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(2)),
            },
        )
        .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, you may draw two cards."),
    )
}
