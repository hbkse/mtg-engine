use crate::ids::FINAL_SHOWDOWN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Final Showdown: Spree (Choose one or more additional costs.)
// + {1} — All creatures lose all abilities until end of turn.
// + {1} — Choose a creature you control. It gains indestructible until end of turn.
// + {3}{W}{W} — Destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FINAL_SHOWDOWN, "Final Showdown", "{W}").spree(vec![
        (
            "{1}",
            vec![],
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    ..Default::default()
                }),
            ),
        ),
        (
            "{1}",
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::creature().you_control(),
                    1,
                )
                .named("chosen"),
                Effect::gain_keyword(Objects::named("chosen"), Keyword::Indestructible),
            ]),
        ),
        (
            "{3}{W}{W}",
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        ),
    ])
}
