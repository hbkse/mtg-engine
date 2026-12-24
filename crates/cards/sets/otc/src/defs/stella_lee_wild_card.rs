use crate::helpers::*;
use crate::ids::STELLA_LEE_WILD_CARD;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stella Lee, Wild Card: Whenever you cast your second spell each turn, exile the top card of your library. Until the end of your next turn, you may play that card.
// {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy. Activate only if you've cast three or more spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STELLA_LEE_WILD_CARD,
        "Stella Lee, Wild Card",
        "{1}{U}{R}",
        &["Human", "Rogue"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Whenever you cast your second spell each turn, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
                n: 3,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
                Effect::copy_spell(0),
            )
        })
        .with_text("{T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy. Activate only if you've cast three or more spells this turn."),
    )
}
