use crate::helpers::*;
use crate::ids::LAZAV_THE_MULTIFARIOUS;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lazav, the Multifarious: When Lazav enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {X}: Lazav becomes a copy of target creature card in your graveyard with mana value X, except its name is Lazav, the Multifarious, it's legendary in addition to its other types, and it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAZAV_THE_MULTIFARIOUS,
        "Lazav, the Multifarious",
        "{U}{B}",
        &["Shapeshifter"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When Lazav enters, surveil 1."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::X),
            )],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    name: Some("Lazav, the Multifarious".to_string()),
                    add_supertypes: vec![Supertype::Legendary],
                    ..Default::default()
                },
                keep_this_ability: true,
                until_end_of_turn: false,
            },
        )
        .with_text("{X}: Lazav becomes a copy of target creature card in your graveyard with mana value X, except its name is Lazav, the Multifarious, it's legendary in addition to its other types, and it has this ability."),
    )
}
