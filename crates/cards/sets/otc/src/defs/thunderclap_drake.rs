use crate::helpers::*;
use crate::ids::THUNDERCLAP_DRAKE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Thunderclap Drake: Flying
// Instant and sorcery spells you cast cost {1} less to cast.
// {2}{U}, Sacrifice this creature: When you next cast an instant or sorcery spell this turn, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERCLAP_DRAKE,
        "Thunderclap Drake",
        "{1}{U}",
        &["Drake"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::SacrificeThis],
            vec![],
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                effect: Box::new(Effect::copy_spell(Objects::Triggering).times(Amount::times_commander_cast())),
                targets: vec![],
                this_turn: true,
            },
        )
        .with_text("{2}{U}, Sacrifice this creature: When you next cast an instant or sorcery spell this turn, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies."),
    )
}
