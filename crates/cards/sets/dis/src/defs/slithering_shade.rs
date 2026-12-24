use crate::helpers::*;
use crate::ids::SLITHERING_SHADE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Slithering Shade: Defender (This creature can't attack.)
// {B}: This creature gets +1/+1 until end of turn.
// Hellbent — This creature can attack as though it didn't have defender as long as you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLITHERING_SHADE,
        "Slithering Shade",
        "{B}",
        &["Shade"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
    .with_ability(self_static(
        hellbent(),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
