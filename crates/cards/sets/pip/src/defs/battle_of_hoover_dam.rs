use crate::helpers::*;
use crate::ids::BATTLE_OF_HOOVER_DAM;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Battle of Hoover Dam: As this enchantment enters, choose NCR or Legion.
// • NCR — At the beginning of your end step, return target creature card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it.
// • Legion — Whenever a creature you control dies, put two +1/+1 counters on target creature you control.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    let anchor = |word: usize, ability: Ability| {
        Ability::as_long_as(
            Condition::AnchorWordChosen(word),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(ability),
            },
        )
    };
    CardDefinition::enchantment(BATTLE_OF_HOOVER_DAM, "Battle of Hoover Dam", "{3}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(anchor(
            0,
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(3))],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(CounterKind::finality(), 1.into())],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("At the beginning of your end step, return target creature card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it."),
        ))
        .with_ability(anchor(
            1,
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![TargetSpec::creature().you_control()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            )
            .with_text("Whenever a creature you control dies, put two +1/+1 counters on target creature you control."),
        ))
}
