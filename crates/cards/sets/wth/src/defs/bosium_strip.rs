use crate::helpers::*;
use crate::ids::BOSIUM_STRIP;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bösium Strip: {3}, {T}: Until end of turn, you may cast instant and sorcery spells from the top of your graveyard. If a spell cast this way would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOSIUM_STRIP, "Bösium Strip", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::MayPlay {
                filter: instant_or_sorcery_in_your_graveyard()
                    .top_of_graveyard_among(ObjectFilter::card_in_graveyard()),
                cast_only: true,
                free: false,
                once_per_type: false,
                condition: None,
                additional_costs: vec![],
                life_for_mana_value: false,
                exiled_instead_of_graveyard: true,
            })]),
        )
        .with_text("{3}, {T}: Until end of turn, you may cast instant and sorcery spells from the top of your graveyard. If a spell cast this way would be put into a graveyard, exile it instead."),
    )
}
