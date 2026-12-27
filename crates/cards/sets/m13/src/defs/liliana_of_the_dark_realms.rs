use crate::helpers::*;
use crate::ids::LILIANA_OF_THE_DARK_REALMS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana of the Dark Realms: +1: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.
// −3: Target creature gets +X/+X or -X/-X until end of turn, where X is the number of Swamps you control.
// −6: You get an emblem with "Swamps you control have '{T}: Add {B}{B}{B}{B}.'"
pub fn card() -> CardDefinition {
    let swamps = || ObjectFilter::permanent().subtype("Swamp").you_control();
    let pump = |sign: i32| Effect::Pump {
        what: Objects::Target(0),
        power: Amount::Scaled(Box::new(count(swamps())), sign),
        toughness: Amount::Scaled(Box::new(count(swamps())), sign),
    };
    CardDefinition::planeswalker(
        LILIANA_OF_THE_DARK_REALMS,
        "Liliana of the Dark Realms",
        "{2}{B}{B}",
        "Liliana",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Swamp"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("+1: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        // Rule 608.2d: the choice is made as it resolves; X is counted then
        // (608.2h).
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::ChoiceOf(vec![pump(1).worded("+X/+X"), pump(-1).worded("-X/-X")]),
        )
        .with_text("−3: Target creature gets +X/+X or -X/-X until end of turn, where X is the number of Swamps you control."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::GrantAbility {
                    filter: swamps(),
                    ability: Box::new(tap_mana_ability(Effect::produce(ManaProduce::Fixed(
                        vec![ManaType::Black; 4],
                    )))),
                })],
            },
        )
        .with_text("−6: You get an emblem with \"Swamps you control have '{T}: Add {B}{B}{B}{B}.'\""),
    )
}
