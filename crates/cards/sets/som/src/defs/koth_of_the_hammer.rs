use crate::ids::KOTH_OF_THE_HAMMER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Koth of the Hammer: +1: Untap target Mountain. It becomes a 4/4 red Elemental creature until end of turn. It's still a land.
// −2: Add {R} for each Mountain you control.
// −5: You get an emblem with "Mountains you control have '{T}: This land deals 1 damage to any target.'"
pub fn card() -> CardDefinition {
    let mountains = || ObjectFilter::permanent().subtype("Mountain").you_control();
    CardDefinition::planeswalker(
        KOTH_OF_THE_HAMMER,
        "Koth of the Hammer",
        "{2}{R}{R}",
        "Koth",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Mountain"))],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".to_string()],
                        set_colors: Some(vec![Color::Red]),
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("+1: Untap target Mountain. It becomes a 4/4 red Elemental creature until end of turn. It's still a land."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Red,
                filter: mountains(),
            }),
        )
        .with_text("−2: Add {R} for each Mountain you control."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::GrantAbility {
                    filter: mountains(),
                    ability: Box::new(
                        Ability::activated(
                            vec![Cost::Tap],
                            vec![TargetSpec::any_target()],
                            Effect::damage(1, 0),
                        )
                        .with_text("{T}: This land deals 1 damage to any target."),
                    ),
                })],
            },
        )
        .with_text("−5: You get an emblem with \"Mountains you control have '{T}: This land deals 1 damage to any target.'\""),
    )
}
