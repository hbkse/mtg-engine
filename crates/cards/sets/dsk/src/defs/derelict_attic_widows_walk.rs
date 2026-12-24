use crate::helpers::*;
use crate::ids::DERELICT_ATTIC_WIDOWS_WALK;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Derelict Attic // Widow's Walk
// Derelict Attic: When you unlock this door, you draw two cards and you lose 2 life.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Widow's Walk: Whenever a creature you control attacks alone, it gets +1/+0 and gains deathtouch until end of turn.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = DERELICT_ATTIC_WIDOWS_WALK;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Derelict Attic", "{2}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
                )
                .with_text("When you unlock this door, you draw two cards and you lose 2 life."),
            ),
        CardDefinition::enchantment(id, "Widow's Walk", "{3}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::attacks_alone(creatures_you_control()),
                    vec![],
                    Effect::seq(vec![
                        Effect::pump(Objects::Triggering, 1, 0),
                        Effect::gain_keyword(Objects::Triggering, Deathtouch),
                    ]),
                )
                .with_text("Whenever a creature you control attacks alone, it gets +1/+0 and gains deathtouch until end of turn."),
            ),
    )
}
