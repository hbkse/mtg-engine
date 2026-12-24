use crate::ids::DETECTION_TOWER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{ManaCost, ManaType::Colorless};
use mtg_engine_core::target::ObjectFilter;

// Detection Tower: {T}: Add {C}.
// {1}, {T}: Until end of turn, your opponents and creatures your opponents control with hexproof can be the targets of spells and abilities you control as though they didn't have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::land(DETECTION_TOWER, "Detection Tower")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap()), Cost::Tap],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::TargetAsThoughNoHexproof {
                        players: Who::Opponent,
                        objects: ObjectFilter::creature().opponent_controls(),
                    })]),
            )
            .with_text("{1}, {T}: Until end of turn, your opponents and creatures your opponents control with hexproof can be the targets of spells and abilities you control as though they didn't have hexproof."),
        )
}
