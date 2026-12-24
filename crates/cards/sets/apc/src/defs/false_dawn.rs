use crate::ids::FALSE_DAWN;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaType};

// False Dawn: Until end of turn, spells and abilities you control that would add colored mana instead add that much white mana. Until end of turn, you may spend white mana as though it were mana of any color.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FALSE_DAWN, "False Dawn", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::grant_player_abilities(vec![
                // Rules 106.3 / 614.1a.
                Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::ColoredManaAdded { by: Who::You },
                    instead: Instead::ProducesType {
                        options: vec![ManaType::White],
                        amount: None,
                    },
                }),
                // Rule 609.4b.
                Ability::Static(StaticAbility::spend_mana_as_though(
                    Some(Color::White),
                    None,
                )),
            ]),
            Effect::draw(1),
        ]),
    )
}
