use crate::ids::LABYRINTH_GUARDIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Labyrinth Guardian: When this creature becomes the target of a spell, sacrifice it.
// Embalm {3}{U} ({3}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Illusion Warrior with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LABYRINTH_GUARDIAN,
        "Labyrinth Guardian",
        "{1}{U}",
        &["Illusion", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::Any)
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell, sacrifice it."),
    )
    .with_ability(Ability::embalm("{3}{U}"))
}
