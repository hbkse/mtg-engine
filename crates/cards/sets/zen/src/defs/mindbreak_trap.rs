use crate::helpers::*;
use crate::ids::MINDBREAK_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::target::*;

// Mindbreak Trap: If an opponent cast three or more spells this turn, you may pay {0} rather than pay this spell's mana cost.
// Exile any number of target spells.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MINDBREAK_TRAP, "Mindbreak Trap", "{2}{U}{U}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::count_this_turn(
                    EventFilter::new(EventKind::SpellCast).by(Who::Opponent),
                ),
                n: 3,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::spell().any_number()],
            Effect::exile(Objects::EachTarget),
        )
}
