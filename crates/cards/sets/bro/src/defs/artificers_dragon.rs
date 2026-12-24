use crate::helpers::*;
use crate::ids::ARTIFICERS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::Predicate;

// Artificer's Dragon: Flying
// {R}: Artifact creatures you control get +1/+0 until end of turn.
// Unearth {3}{R}{R} ({3}{R}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARTIFICERS_DRAGON,
        "Artificer's Dragon",
        "{6}",
        &["Dragon"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            pump_all(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                Amount::Fixed(1),
            ),
        )
        .with_text("{R}: Artifact creatures you control get +1/+0 until end of turn."),
    )
    .with_ability(Ability::unearth("{3}{R}{R}"))
}
