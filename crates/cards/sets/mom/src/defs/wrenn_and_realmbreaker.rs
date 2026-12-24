use crate::helpers::*;
use crate::ids::WRENN_AND_REALMBREAKER;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Haste, Hexproof, Vigilance},
    StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, CharacteristicChanges, Effect, ManaProduce, Objects,
    PlayerRef, RestDestination,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Wrenn and Realmbreaker: Lands you control have "{T}: Add one mana of any color."
// +1: Up to one target land you control becomes a 3/3 Elemental creature with vigilance, hexproof, and haste until your next turn. It's still a land.
// −2: Mill three cards. You may put a permanent card from among the milled cards into your hand.
// −7: You get an emblem with "You may play lands and cast permanent spells from your graveyard."
pub fn card() -> CardDefinition {
    let land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::planeswalker(
        WRENN_AND_REALMBREAKER,
        "Wrenn and Realmbreaker",
        "{1}{G}{G}",
        "Wrenn",
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: land(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )),
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(land()).optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_base_pt: Some((3, 3)),
                    add_abilities: vec![
                        Ability::Keyword(Vigilance),
                        Ability::Keyword(Hexproof),
                        Ability::Keyword(Haste),
                    ],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            })),
        )
        .with_text("+1: Up to one target land you control becomes a 3/3 Elemental creature with vigilance, hexproof, and haste until your next turn. It's still a land."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }.named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: permanent_card(FilterZone::Any),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("−2: Mill three cards. You may put a permanent card from among the milled cards into your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                abilities: vec![Ability::Static(StaticAbility::may_play(
                    permanent_card(FilterZone::Graveyard).you_own(),
                ))],
                player: PlayerRef::Controller,
            },
        )
        .with_text("−7: You get an emblem with \"You may play lands and cast permanent spells from your graveyard.\""),
    )
}
