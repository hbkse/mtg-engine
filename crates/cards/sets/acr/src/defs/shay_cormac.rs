use crate::helpers::*;
use crate::ids::SHAY_CORMAC;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Shay Cormac: {1}: Permanents your opponents control lose hexproof, indestructible, protection, shroud, and ward until end of turn.
// Whenever a creature an opponent controls becomes the target of a spell or ability you control, put a bounty counter on that creature.
// Whenever a creature with a bounty counter on it dies, put two +1/+1 counters on Shay Cormac.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAY_CORMAC, "Shay Cormac", "{W}{B}", &["Human", "Knight", "Rogue"], 1, 1)
        .legendary()
        .with_ability(
            // Rule 611.2c: the permanents affected are fixed as it resolves.
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::Continuous {
                    what: Objects::Matching(ObjectFilter::permanent().opponent_controls()),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![
                            Keyword::Hexproof,
                            Keyword::Indestructible,
                            Keyword::Shroud,
                        ],
                        lose_keyword_abilities: vec![
                            KeywordAbility::Protection,
                            KeywordAbility::Ward,
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}: Permanents your opponents control lose hexproof, indestructible, protection, shroud, and ward until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::creature().opponent_controls(), Who::You),
                vec![],
                put_counters(Objects::TriggeringOther, named("bounty"), 1),
            )
            .with_text("Whenever a creature an opponent controls becomes the target of a spell or ability you control, put a bounty counter on that creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().with_counter(named("bounty"))),
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
            )
            .with_text("Whenever a creature with a bounty counter on it dies, put two +1/+1 counters on Shay Cormac."),
        )
}
