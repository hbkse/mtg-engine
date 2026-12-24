use crate::helpers::*;
use crate::ids::QUEST_FOR_PURE_FLAME;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Quest for Pure Flame: Whenever a source you control deals damage to an opponent, you may put a quest counter on this enchantment.
// Remove four quest counters from this enchantment and sacrifice it: If any source you control would deal damage to a permanent or player this turn, it deals double that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUEST_FOR_PURE_FLAME, "Quest for Pure Flame", "{R}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    None,
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever a source you control deals damage to an opponent, you may put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("quest"),
                        count: 4,
                    },
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::DamageDealt {
                        source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                        opponents_only: false,
                        combat: None,
                        to: None,
                        to_player: None,
                    },
                    instead: Instead::Double,
                })]),
            )
            .with_text("Remove four quest counters from this enchantment and sacrifice it: If any source you control would deal damage to a permanent or player this turn, it deals double that damage to that permanent or player instead."),
        )
}
