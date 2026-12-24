use crate::helpers::*;
use crate::ids::GLARING_SPOTLIGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Glaring Spotlight: Creatures your opponents control with hexproof can be the targets of spells and abilities you control as though they didn't have hexproof.
// {3}, Sacrifice this artifact: Creatures you control gain hexproof until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLARING_SPOTLIGHT, "Glaring Spotlight", "{1}")
        // Rule 702.11b: hexproof never stops a creature's controller from
        // targeting it, so only the other players' spells and abilities
        // need the exception (`players: You` gives no player anything).
        .with_ability(Ability::Static(StaticAbility::TargetAsThoughNoHexproof {
            players: Who::You,
            objects: ObjectFilter::creature().opponent_controls(),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Hexproof,
                    ),
                    Effect::restrict(
                        Objects::Matching(creatures_you_control()),
                        Restriction::CantBeBlocked,
                    ),
                ]),
            )
            .with_text("{3}, Sacrifice this artifact: Creatures you control gain hexproof until end of turn and can't be blocked this turn."),
        )
}
