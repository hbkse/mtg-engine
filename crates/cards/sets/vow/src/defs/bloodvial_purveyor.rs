use crate::helpers::*;
use crate::ids::BLOODVIAL_PURVEYOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Bloodvial Purveyor: Flying, trample
// Whenever an opponent casts a spell, that player creates a Blood token.
// Whenever this creature attacks, it gets +1/+0 until end of turn for each Blood token defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODVIAL_PURVEYOR,
        "Bloodvial Purveyor",
        "{2}{B}{B}",
        &["Vampire"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Triggering,
                token("vow", token_ids::BLOOD),
                Amount::Fixed(1),
            ),
        )
        .with_text("Whenever an opponent casts a spell, that player creates a Blood token."),
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(
                ObjectFilter::permanent()
                    .token(true)
                    .subtype("Blood")
                    .controlled_by(ControllerFilter::DefendingPlayer),
            ),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each Blood token defending player controls."),
    )
}
