use crate::helpers::*;
use crate::ids::GWAFA_HAZID_PROFITEER;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gwafa Hazid, Profiteer: {W}{U}, {T}: Put a bribery counter on target creature you don't control. Its controller draws a card.
// Creatures with bribery counters on them can't attack or block.
pub fn card() -> CardDefinition {
    let bribed = || ObjectFilter::creature().with_counter(CounterKind::Named("bribery".into()));
    CardDefinition::creature(
        GWAFA_HAZID_PROFITEER,
        "Gwafa Hazid, Profiteer",
        "{1}{W}{U}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}"), Cost::Tap],
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::Named("bribery".into()), 1),
                Effect::DrawCards {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("{W}{U}, {T}: Put a bribery counter on target creature you don't control. Its controller draws a card."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: bribed(),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: bribed(),
        restriction: Restriction::CantBlock,
    }))
}
