use crate::helpers::*;
use crate::ids::SPIKED_CORRIDOR_TORTURE_PIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spiked Corridor // Torture Pit
// Spiked Corridor: When you unlock this door, create three 1/1 red Devil creature tokens with "When this token dies, it deals 1 damage to any target."
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Torture Pit: If a source you control would deal noncombat damage to an opponent, it deals that much damage plus 2 instead.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = SPIKED_CORRIDOR_TORTURE_PIT;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Spiked Corridor", "{3}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::create_tokens(token("dsc", token_ids::DEVIL), 3),
                )
                .with_text("When you unlock this door, create three 1/1 red Devil creature tokens with \"When this token dies, it deals 1 damage to any target.\""),
            ),
        CardDefinition::enchantment(id, "Torture Pit", "{3}{R}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::DamageDealt {
                    source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    opponents_only: false,
                    combat: Some(false),
                    to: None,
                    to_player: Some(Who::Opponent),
                },
                instead: Instead::Plus(Amount::Fixed(2)),
            })),
    )
}
