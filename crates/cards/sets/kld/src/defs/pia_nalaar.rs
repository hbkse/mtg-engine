use crate::helpers::*;
use crate::ids::PIA_NALAAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pia Nalaar: When Pia Nalaar enters, create a 1/1 colorless Thopter artifact creature token with flying.
// {1}{R}: Target artifact creature gets +1/+0 until end of turn.
// {1}, Sacrifice an artifact: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIA_NALAAR,
        "Pia Nalaar",
        "{2}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("kld", token_ids::THOPTER_1_1_COLORLESS),
            1,
        ))
        .with_text("When Pia Nalaar enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::object(ObjectFilter::creature().with(
                mtg_engine_core::target::Predicate::Type(vec![CardType::Artifact]),
            ))],
            Effect::pump(0, 1, 0),
        )
        .with_text("{1}{R}: Target artifact creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{1}, Sacrifice an artifact: Target creature can't block this turn."),
    )
}
