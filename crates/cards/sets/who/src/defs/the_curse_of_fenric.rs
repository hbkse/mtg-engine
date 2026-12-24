use crate::helpers::*;
use crate::ids::THE_CURSE_OF_FENRIC;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The Curse of Fenric: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — For each player, destroy up to one target creature that player controls. For each creature destroyed this way, its controller creates a 3/3 green Mutant creature token with deathtouch.
// II — Target nontoken creature becomes a 6/6 legendary Horror creature named Fenric and loses all abilities.
// III — Target Mutant fights another target creature named Fenric.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_CURSE_OF_FENRIC, "The Curse of Fenric", "{2}{G}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().any_number().one_per_controller()],
                Effect::seq(vec![
                    Effect::Destroy(Objects::EachTarget),
                    // Rule 701.8a: destroyed, wherever it went; its controller
                    // as it was destroyed.
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::create_tokens_for(
                            PlayerRef::ThatPlayer,
                            token("who", token_ids::MUTANT_3_3_GREEN),
                            Amount::CountEvents {
                                event: EventFilter::new(EventKind::Destroyed)
                                    .object(
                                        ObjectFilter::in_zone(FilterZone::Any)
                                            .with_type(CardType::Creature),
                                    )
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                                window: Window::ThisResolution,
                            },
                        )),
                    },
                ]),
            )
            .with_text("I — For each player, destroy up to one target creature that player controls. For each creature destroyed this way, its controller creates a 3/3 green Mutant creature token with deathtouch."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(ObjectFilter::creature().token(false))],
                // Rules 205.1a / 611.2a: its other card types and subtypes
                // are replaced; no duration.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_types: Some(vec![CardType::Creature]),
                        set_subtypes: Some(strings(&["Horror"])),
                        add_supertypes: vec![Supertype::Legendary],
                        set_name: Some("Fenric".to_string()),
                        set_base_pt: Some((6, 6)),
                        lose_all_abilities: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("II — Target nontoken creature becomes a 6/6 legendary Horror creature named Fenric and loses all abilities."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![
                    TargetSpec::object(ObjectFilter::permanent().subtype("Mutant")),
                    TargetSpec::object(ObjectFilter::creature().named("Fenric"))
                        .different_from_target(0),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
            .with_text("III — Target Mutant fights another target creature named Fenric."),
        )
}
