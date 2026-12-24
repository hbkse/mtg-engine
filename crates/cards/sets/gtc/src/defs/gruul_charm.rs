use crate::ids::GRUUL_CHARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Gruul Charm: Choose one —
// • Creatures without flying can't block this turn.
// • Gain control of all permanents you own.
// • Gruul Charm deals 3 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRUUL_CHARM, "Gruul Charm", "{R}{G}").modal(vec![
        (
            vec![],
            // Rule 611.2c: a rules change for the turn, covering creatures
            // that arrive later.
            Effect::GrantPlayerAbilities {
                about: None,
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().without_keyword(Keyword::Flying),
                    restriction: Restriction::CantBlock,
                })],
            },
        ),
        (
            vec![],
            Effect::GainControl {
                what: Objects::Matching(ObjectFilter::permanent().you_own()),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        ),
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                amount: Amount::Fixed(3),
            },
        ),
    ])
}
