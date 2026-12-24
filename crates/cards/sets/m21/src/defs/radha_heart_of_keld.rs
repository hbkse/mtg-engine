use crate::helpers::*;
use crate::ids::RADHA_HEART_OF_KELD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Radha, Heart of Keld: During your turn, Radha has first strike.
// You may look at the top card of your library any time, and you may play lands from the top of your library.
// {4}{R}{G}: Radha gets +X/+X until end of turn, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    let lands_you_control = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        RADHA_HEART_OF_KELD,
        "Radha, Heart of Keld",
        "{1}{R}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rule 305.1: playing a land from the top of the library.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Land)
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{R}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: lands_you_control(),
                toughness: lands_you_control(),
            },
        )
        .with_text("{4}{R}{G}: Radha gets +X/+X until end of turn, where X is the number of lands you control."),
    )
}
