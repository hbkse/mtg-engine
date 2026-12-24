use crate::helpers::*;
use crate::ids::MUTAGEN_MAN_LIVING_OOZE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mutagen Man, Living Ooze: Trample
// Activated abilities of artifact tokens you control cost {1} less to activate.
// When Mutagen Man enters, create X Mutagen tokens. (They're artifacts with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUTAGEN_MAN_LIVING_OOZE,
        "Mutagen Man, Living Ooze",
        "{X}{G}{G}",
        &["Ooze", "Mutant"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .token(true)
            .you_control(),
        Amount::Fixed(1),
    )))
    .with_ability(
        // Rule 107.3m: X is the X paid for the spell it was.
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("tmt", token_ids::MUTAGEN)),
                count: Amount::X,
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When Mutagen Man enters, create X Mutagen tokens."),
    )
}
