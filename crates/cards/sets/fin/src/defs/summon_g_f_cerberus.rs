use crate::helpers::*;
use crate::ids::SUMMON_G_F_CERBERUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Summon: G.F. Cerberus: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// II — Double — When you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy.
// III — Triple — When you next cast an instant or sorcery spell this turn, copy it twice. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    let copy_next = |copies: i32| Effect::Delayed {
        at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
        effect: Box::new(Effect::copy_spell(Objects::Triggering).times(Amount::Fixed(copies))),
        targets: vec![],
        this_turn: true,
    };
    CardDefinition::saga(SUMMON_G_F_CERBERUS, "Summon: G.F. Cerberus", "{2}{R}{R}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Dog"])
        .with_pt(3, 3)
        .with_ability(
            Ability::chapter(&[1], vec![], Effect::Surveil(Amount::Fixed(1)))
                .with_text("I — Surveil 1."),
        )
        .with_ability(
            Ability::chapter(&[2], vec![], copy_next(1)).with_text("II — Double — When you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::chapter(&[3], vec![], copy_next(2)).with_text("III — Triple — When you next cast an instant or sorcery spell this turn, copy it twice. You may choose new targets for the copies."),
        )
}
