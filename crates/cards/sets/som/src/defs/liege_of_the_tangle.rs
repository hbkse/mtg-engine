use crate::helpers::*;
use crate::ids::LIEGE_OF_THE_TANGLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Liege of the Tangle: Trample
// Whenever this creature deals combat damage to a player, you may choose any number of target lands you control and put an awakening counter on each of them. Each of those lands is an 8/8 green Elemental creature for as long as it has an awakening counter on it. They're still lands.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        LIEGE_OF_THE_TANGLE,
        "Liege of the Tangle",
        "{6}{G}{G}",
        &["Elemental"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            // "You may choose any number": choosing none is allowed.
            vec![TargetSpec::object(land().you_control()).any_number()],
            Effect::seq(vec![
                put_counters(Objects::EachTarget, named("awakening"), 1),
                Effect::ForEachObject {
                    what: Objects::EachTarget,
                    // Rule 611.2b: for as long as it has an awakening counter.
                    effect: Box::new(Effect::ForAsLongAs {
                        condition: ForAsLongAs::Matches {
                            what: Objects::Affected,
                            filter: land().with_counter(named("awakening")),
                        },
                        effect: Box::new(Effect::Continuous {
                            what: Objects::Affected,
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![CardType::Creature],
                                add_subtypes: vec!["Elemental".to_string()],
                                set_colors: Some(vec![Color::Green]),
                                set_base_pt: Some((8, 8)),
                                ..Default::default()
                            }),
                            until_end_of_turn: true,
                        }),
                    }),
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may choose any number of target lands you control and put an awakening counter on each of them. Each of those lands is an 8/8 green Elemental creature for as long as it has an awakening counter on it. They're still lands."),
    )
}
