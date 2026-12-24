use crate::helpers::*;
use crate::ids::MAGITEK_INFANTRY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Magitek Infantry: This creature gets +1/+0 as long as you control another artifact.
// {2}{W}: Search your library for a card named Magitek Infantry, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGITEK_INFANTRY,
        "Magitek Infantry",
        "{W}",
        &["Robot", "Soldier"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control()
                .other(),
            1,
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::search_library(ObjectFilter::card_in_library().named("Magitek Infantry"), 1, CardDestination::BattlefieldTapped),
        )
        .with_text("{2}{W}: Search your library for a card named Magitek Infantry, put it onto the battlefield tapped, then shuffle."),
    )
}
