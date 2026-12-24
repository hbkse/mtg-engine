use crate::ids::HALLOWED_MOONLIGHT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hallowed Moonlight: Until end of turn, if a creature would enter and it wasn't cast, exile it instead.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HALLOWED_MOONLIGHT, "Hallowed Moonlight", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: ObjectFilter::creature().not_cast(),
                },
                instead: Instead::Exile,
            })]),
            Effect::draw(1),
        ]),
    )
}
