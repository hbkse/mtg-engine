use crate::ids::NOWHERE_TO_RUN;
use mtg_engine_core::ability::{Ability, Keyword::Flash, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nowhere to Run: Flash
// When this enchantment enters, target creature an opponent controls gets -3/-3 until end of turn.
// Creatures your opponents control can be the targets of spells and abilities as though they didn't have hexproof. Ward abilities of those creatures don't trigger.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NOWHERE_TO_RUN, "Nowhere to Run", "{1}{B}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::pump(0, -3, -3),
            )
            .with_text("When this enchantment enters, target creature an opponent controls gets -3/-3 until end of turn."),
        )
        // Rule 702.11b: hexproof never stops a creature's controller from
        // targeting it, so only the other players' spells and abilities
        // need the exception (`players: You` gives no player anything).
        .with_ability(Ability::Static(StaticAbility::TargetAsThoughNoHexproof {
            players: Who::You,
            objects: ObjectFilter::creature().opponent_controls(),
        }))
        .with_ability(Ability::Static(StaticAbility::WardDoesntTrigger {
            filter: ObjectFilter::creature().opponent_controls(),
        }))
}
