use crate::helpers::*;
use crate::ids::JOURNEY_OF_DISCOVERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;

// Journey of Discovery: Choose one —
// • Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.
// • You may play up to two additional lands this turn.
// Entwine {2}{G} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOURNEY_OF_DISCOVERY, "Journey of Discovery", "{2}{G}")
        .with_ability(Ability::entwine("{2}{G}"))
        .modal(vec![
            (vec![], search_basic_lands(2, CardDestination::Hand)),
            (
                vec![],
                Effect::seq(vec![
                    Effect::this_turn_only(StaticAbility::AdditionalLand),
                    Effect::this_turn_only(StaticAbility::AdditionalLand),
                ]),
            ),
        ])
}
