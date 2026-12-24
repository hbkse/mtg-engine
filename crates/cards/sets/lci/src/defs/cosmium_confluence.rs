use crate::helpers::*;
use crate::ids::COSMIUM_CONFLUENCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cosmium Confluence: Choose three. You may choose the same mode more than once.
// • Search your library for a Cave card, put it onto the battlefield tapped, then shuffle.
// • Put three +1/+1 counters on a Cave you control. It becomes a 0/0 Elemental creature with haste. It's still a land.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COSMIUM_CONFLUENCE, "Cosmium Confluence", "{4}{G}").modal_choose(
        3,
        true,
        vec![
            (
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Cave"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            ),
            (
                // Rule 608.2d: the Cave is chosen on resolution (no target);
                // the change has no duration (611.2a).
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent().subtype("Cave").you_control(),
                        1,
                    )
                    .named("chosen"),
                    put_counters(Objects::named("chosen"), CounterKind::PlusOnePlusOne, 3),
                    Effect::Continuous {
                        what: Objects::named("chosen"),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".into()],
                            set_base_pt: Some((0, 0)),
                            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ],
    )
}
