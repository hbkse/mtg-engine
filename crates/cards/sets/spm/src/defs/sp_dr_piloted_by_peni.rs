use crate::helpers::*;
use crate::ids::SP_DR_PILOTED_BY_PENI;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// SP//dr, Piloted by Peni: Vigilance
// When SP//dr enters, put a +1/+1 counter on target creature.
// Whenever a modified creature you control deals combat damage to a player, draw a card. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SP_DR_PILOTED_BY_PENI,
        "SP//dr, Piloted by Peni",
        "{3}{W}{U}",
        &["Spider", "Hero"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When SP//dr enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 700.9: modified.
            Trigger::deals_damage(
                ObjectFilter::creature().you_control().modified(true),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a modified creature you control deals combat damage to a player, draw a card."),
    )
}
