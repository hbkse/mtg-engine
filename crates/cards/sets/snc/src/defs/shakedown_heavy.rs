use crate::ids::SHAKEDOWN_HEAVY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shakedown Heavy: Menace
// Whenever this creature attacks, defending player may have you draw a card. If they do, untap this creature and remove it from combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAKEDOWN_HEAVY,
        "Shakedown Heavy",
        "{2}{B}",
        &["Ogre", "Warrior"],
        6,
        4,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            // The "may" is the defending player's choice.
            Effect::ChosenBy {
                chooser: PlayerRef::DefendingPlayer,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::draw(1),
                        Effect::Untap(Objects::This),
                        Effect::RemoveFromCombat(Objects::This),
                    ])),
                }),
            },
        )
        .with_text("Whenever this creature attacks, defending player may have you draw a card. If they do, untap this creature and remove it from combat."),
    )
}
