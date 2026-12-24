use crate::ids::BORNE_UPON_A_WIND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Borne Upon a Wind: You may cast spells this turn as though they had flash.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BORNE_UPON_A_WIND, "Borne Upon a Wind", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::grant_player_abilities(vec![Ability::Static(
                StaticAbility::CastAsThoughFlash {
                    spells: ObjectFilter::spell(),
                },
            )]),
            Effect::draw(1),
        ]),
    )
}
