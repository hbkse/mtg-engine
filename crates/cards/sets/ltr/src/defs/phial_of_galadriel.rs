use crate::helpers::*;
use crate::ids::PHIAL_OF_GALADRIEL;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;

// Phial of Galadriel: If you would draw a card while you have no cards in hand, draw two cards instead.
// If you would gain life while you have 5 or less life, you gain twice that much life instead.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHIAL_OF_GALADRIEL, "Phial of Galadriel", "{3}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(hellbent()),
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::draw(2))),
        }))
        .with_ability(Ability::as_long_as(
            fateful_hour(),
            StaticAbility::Replace {
                event: ProposedEvent::life_gained(Who::You),
                instead: Instead::Double,
            },
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
