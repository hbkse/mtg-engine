use crate::helpers::*;
use crate::ids::RAKDOS_PIT_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rakdos Pit Dragon: {R}{R}: This creature gains flying until end of turn.
// {R}: This creature gets +1/+0 until end of turn.
// Hellbent — This creature has double strike as long as you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_PIT_DRAGON,
        "Rakdos Pit Dragon",
        "{2}{R}{R}",
        &["Dragon"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{R}{R}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(self_static(
        hellbent(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
