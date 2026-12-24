use crate::helpers::{opponents_creature, strings, token_copy};
use crate::ids::HUNTED_BY_THE_FAMILY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Hunted by The Family: Choose up to four target creatures you don't control. For each of them, that creature's controller faces a villainous choice — That creature becomes a 1/1 white Human creature and loses all abilities, or you create a token that's a copy of it.
pub fn card() -> CardDefinition {
    let it = || Objects::named("that creature");
    CardDefinition::sorcery(HUNTED_BY_THE_FAMILY, "Hunted by The Family", "{5}{U}{U}").spell(
        vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(4))],
        Effect::ForEachObject {
            what: Objects::EachTarget,
            effect: Box::new(Effect::seq(vec![
                Effect::call("that creature", Objects::Affected),
                Effect::faces_villainous_choice(
                    PlayerRef::ControllerOf(That::Called("that creature".into())),
                    [
                        (
                            "That creature becomes a 1/1 white Human creature and loses all abilities",
                            // Rule 205.1a: its other card types and creature
                            // types are replaced. No duration: 611.2a.
                            Effect::Continuous {
                                what: it(),
                                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                    set_types: Some(vec![CardType::Creature]),
                                    set_subtypes: Some(strings(&["Human"])),
                                    set_colors: Some(vec![Color::White]),
                                    set_base_pt: Some((1, 1)),
                                    lose_all_abilities: true,
                                    ..Default::default()
                                }),
                                until_end_of_turn: false,
                            },
                        ),
                        (
                            "You create a token that's a copy of it",
                            token_copy(it(), Default::default()),
                        ),
                    ],
                ),
            ])),
        },
    )
}
