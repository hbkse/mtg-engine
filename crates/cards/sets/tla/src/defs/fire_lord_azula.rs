use crate::ids::FIRE_LORD_AZULA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fire Lord Azula: Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
// Whenever you cast a spell while Fire Lord Azula is attacking, copy that spell. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_LORD_AZULA,
        "Fire Lord Azula",
        "{1}{U}{B}{R}",
        &["Human", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::firebending(2))
    .with_ability(
        // Rule 603.2: "while" is checked only as the spell is cast.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::you_cast(ObjectFilter::spell())),
                condition: Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().attacking(),
                },
            },
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast a spell while Fire Lord Azula is attacking, copy that spell. You may choose new targets for the copy."),
    )
}
