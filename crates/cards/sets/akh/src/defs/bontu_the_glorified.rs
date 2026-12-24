use crate::helpers::*;
use crate::ids::BONTU_THE_GLORIFIED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Bontu the Glorified: Menace, indestructible
// Bontu can't attack or block unless a creature died under your control this turn.
// {1}{B}, Sacrifice another creature: Scry 1. Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BONTU_THE_GLORIFIED, "Bontu the Glorified", "{2}{B}", &["God"], 4, 6).legendary().with_keywords(&[Keyword::Menace, Keyword::Indestructible])
    .with_ability(self_static(
        Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::dies(
            ObjectFilter::creature().you_control(),
        )))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature().you_control().other()),
            ],
            vec![],
            Effect::seq(vec![Effect::scry(1), drain(1)]),
        )
        .with_text("{1}{B}, Sacrifice another creature: Scry 1. Each opponent loses 1 life and you gain 1 life."),
    )
}
